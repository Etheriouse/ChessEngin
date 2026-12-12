use core::fmt;

pub const SIZE: i8 = 8;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, uniffi::Record)]
pub struct Pos {
    pub i: i8,
    pub j: i8,
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]

pub struct Piece {
    pub color: bool,
    pub kind: Type,
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, uniffi::Enum)]
pub enum Type {
    King,
    Queen,
    Rook,
    Knight,
    Bishop,
    Pawn,
}

impl Type {
    pub fn san(&self) -> &str {
        match self {
            Type::King => "K",
            Type::Queen => "Q",
            Type::Rook => "R",
            Type::Bishop => "B",
            Type::Knight => "N",
            Type::Pawn => "",
        }
    }

    pub fn value(&self) -> f32 {
        match self {
            Type::King => 0.0f32,
            Type::Queen => 9.0f32,
            Type::Rook => 5.0f32,
            Type::Bishop => 3.3f32,
            Type::Knight => 3.2f32,
            Type::Pawn => 1.0f32,
        }
    }
}

/**
 * Constructor
 */

impl Pos {
    pub fn at(s: &str) -> Self {
        let b = s.as_bytes();

        Self {
            i: SIZE - (b[1] - b'0') as i8,
            j: (b[0] - b'a') as i8,
        }
    }

    pub fn is(i: i8, j: i8) -> Self {
        Self { i, j }
    }

    pub fn from(&self, i: i8, j: i8) -> Self {
        Self {
            i: self.i + i,
            j: self.j + j,
        }
    }
}

impl Piece {
    pub fn new(color: bool, kind: Type) -> Self {
        Self { color, kind }
    }
}

/**
 * Index help
 */

impl Pos {
    pub fn index(&self) -> usize {
        return ((self.i) * SIZE + self.j) as usize;
    }

    pub fn indexa(&self, i: i8, j: i8) -> usize {
        return ((self.i + i) * SIZE + (self.j + j)) as usize;
    }
}

/**
 * Pretty print struct
 */

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(f, "{}{}", (b'a' + (self.j) as u8) as char, SIZE - self.i);
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::King => write!(f, "King"),
            Type::Queen => write!(f, "Queen"),
            Type::Rook => write!(f, "Rook"),
            Type::Bishop => write!(f, "Bishop"),
            Type::Knight => write!(f, "Knight"),
            Type::Pawn => write!(f, "Pawn"),
        }
    }
}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return write!(
            f,
            "{} {}",
            if self.color { "White" } else { "Black" },
            self.kind
        );
    }
}

impl Piece {
    pub fn icon(&self) -> &str {
        if self.color {
            match self.kind {
                Type::King => "♚",
                Type::Queen => "♛",
                Type::Rook => "♜",
                Type::Bishop => "♝",
                Type::Knight => "♞",
                Type::Pawn => "♟",
            }
        } else {
            match self.kind {
                Type::King => "♔",
                Type::Queen => "♕",
                Type::Rook => "♖",
                Type::Bishop => "♗",
                Type::Knight => "♘",
                Type::Pawn => "♙",
            }
        }
    }

    pub fn san(&self) -> &str {
        return self.kind.san();
    }

    pub fn value(&self) -> f32 {
        self.kind.value()
    }

    pub fn to_fen(&self) -> char {
        let c = match self.kind {
            Type::King => 'k',
            Type::Queen => 'q',
            Type::Rook => 'r',
            Type::Knight => 'n',
            Type::Bishop => 'b',
            Type::Pawn => 'p',
        };

        if self.color {
            c.to_ascii_uppercase()
        } else {
            c
        }
    }

    pub fn from_fen(c: char) -> Option<Self> {
        let kind = match c.to_ascii_lowercase() {
            'k' => Type::King,
            'q' => Type::Queen,
            'r' => Type::Rook,
            'n' => Type::Knight,
            'b' => Type::Bishop,
            'p' => Type::Pawn,
            _ => return None,
        };

        Some(Self::new(c.is_ascii_uppercase(), kind))
    }
}
