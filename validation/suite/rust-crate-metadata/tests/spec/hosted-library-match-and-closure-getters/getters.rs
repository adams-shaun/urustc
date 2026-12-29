#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ZoneKind {
    Library,
    Hand,
    Graveyard,
    Exile,
    Battlefield,
    Stack,
    Command,
    Sideboard,
    PhasedOut,
    Gone,
}

#[derive(Clone, Copy)]
pub struct Zone {
    kind_raw: u8,
    player: u8,
}

impl Zone {
    pub fn new(kind_raw: u8, player: u8) -> Self {
        Self { kind_raw, player }
    }

    fn player_index(self) -> usize {
        self.player as usize
    }

    pub fn kind(self) -> ZoneKind {
        match self.kind_raw {
            0 => ZoneKind::Library,
            1 => ZoneKind::Hand,
            2 => ZoneKind::Graveyard,
            3 => ZoneKind::Exile,
            4 => ZoneKind::Battlefield,
            5 => ZoneKind::Stack,
            7 => ZoneKind::Command,
            8 => ZoneKind::Sideboard,
            9 => ZoneKind::PhasedOut,
            _ => ZoneKind::Gone,
        }
    }

    pub fn slot(self, players: usize) -> usize {
        match self.kind() {
            ZoneKind::Battlefield => 4 * players,
            ZoneKind::Stack => 4 * players + 1,
            ZoneKind::Gone => 4 * players + 2,
            ZoneKind::Command => 4 * players + 3,
            ZoneKind::Sideboard => 4 * players + 4 + self.player_index(),
            ZoneKind::PhasedOut => 5 * players + 4,
            k => (k as usize) * players + self.player_index(),
        }
    }
}

pub struct Entry {
    pub face_down: Option<u32>,
    pub copy: Option<(u32, bool)>,
    pub base: u32,
}

impl Entry {
    fn is_own(&self, c: &(u32, bool)) -> bool {
        c.1
    }

    pub fn copied_card(&self) -> Option<u32> {
        match self.face_down {
            Some(card) => Some(card),
            None => self.copy.as_ref().filter(|c| !self.is_own(c)).map(|c| c.0),
        }
    }

    pub fn current(&self) -> u32 {
        self.copied_card().unwrap_or_else(|| self.base + 100)
    }
}
