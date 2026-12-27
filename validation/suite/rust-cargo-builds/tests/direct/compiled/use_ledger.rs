use ledger::Ledger;

fn main() {
    let mut ledger = Ledger {
        entries: Vec::new(),
        fees: 0,
    };
    assert_eq!(ledger.post(&[50, 0, 200]), 49 + 196);
    assert_eq!(ledger.post(&[2_000]), 49 + 196 + 1_980);
    assert_eq!(ledger.entries[0], 1_980);
    assert_eq!(ledger.fees, 1 + 4 + 20);
}
