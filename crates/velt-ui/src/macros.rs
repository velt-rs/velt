//! Optionale Zero-Cost-Makros für extrem knappe deklarative UI-Bäume in reinem Rust.
//!
//! Statt tief verschachtelter `.child(...)`-Ketten:
//! ```ignore
//! vstack![
//!     title("Hallo"),
//!     hstack![button_primary("+1"), button_outline("Reset")],
//! ].gap(12.0)
//! ```

/// Vertikale Spalte mit beliebigen Kindern (`col().child(...)`).
#[macro_export]
macro_rules! vstack {
    () => {
        $crate::col()
    };
    ($($child:expr),+ $(,)?) => {
        $crate::col()$(.child($child))+
    };
}

/// Horizontale Zeile mit beliebigen Kindern (`row().child(...)`).
#[macro_export]
macro_rules! hstack {
    () => {
        $crate::row()
    };
    ($($child:expr),+ $(,)?) => {
        $crate::row()$(.child($child))+
    };
}

/// Überlagernder Z-Stack mit beliebigen Kindern (`stack().child(...)`).
#[macro_export]
macro_rules! zstack {
    () => {
        $crate::stack()
    };
    ($($child:expr),+ $(,)?) => {
        $crate::stack()$(.child($child))+
    };
}

/// shadcn Card mit beliebigen Kindern (`card().child(...)`).
#[macro_export]
macro_rules! card_box {
    () => {
        $crate::widgets::card()
    };
    ($($child:expr),+ $(,)?) => {
        $crate::widgets::card()$(.child($child))+
    };
}
