// A library with functions that no client can reach. No client provides the
// foreign function: `post` is the only caller of `settle` and never asks for
// that path.
unsafe extern "C" {
    safe fn optional_audit(fees: u64) -> u64;
}

pub struct Ledger {
    pub entries: Vec<u64>,
    pub fees: u64,
}

impl Ledger {
    /// Adds what `amounts` come to after fees, and returns the new total.
    #[inline(never)]
    pub fn post(&mut self, amounts: &[u64]) -> u64 {
        settle(self, amounts, false)
    }
}

/// Too long to be worth a copy at each of several calls. It has only one.
fn settle(ledger: &mut Ledger, amounts: &[u64], audited: bool) -> u64 {
    for &amount in amounts {
        let fee = match amount {
            0 => continue,
            1..100 => 1,
            100..1_000 => amount / 50,
            1_000..100_000 => amount / 100,
            _ => 1_000 + amount / 1_000,
        };
        ledger.fees += fee;
        ledger.entries.push(amount - fee);
    }
    if audited {
        ledger.fees = optional_audit(ledger.fees);
    }
    let mut largest = 0;
    for (at, &entry) in ledger.entries.iter().enumerate() {
        if entry > ledger.entries[largest] {
            largest = at;
        }
    }
    if !ledger.entries.is_empty() {
        ledger.entries.swap(0, largest);
    }
    ledger.entries.iter().sum()
}
