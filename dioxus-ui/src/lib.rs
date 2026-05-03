pub mod elements {
    pub mod button;
    pub mod logo;
    pub mod badge;
    
    pub use button::Button;
    pub use logo::Logo;
    pub use badge::{Badge, BadgeColor};
}

pub mod forms {
    pub mod sign_up_form;
    pub use sign_up_form::SignUpForm;
}

pub mod navigation {
    pub mod layout;
    pub mod intro;
    pub use layout::Layout;
    pub use intro::{Intro, IntroFooter};
}

pub mod feedback {
    pub mod dialog;
    pub use dialog::*;
}

pub mod layouts {
    pub mod formatted_date;
    pub use formatted_date::FormattedDate;
}

pub mod effects {
    pub mod star_field;
    pub mod theme_toggle;
    pub use star_field::StarField;
    pub use theme_toggle::ThemeToggle;
}

// Prelude 平坦化导出
pub mod prelude {
    pub use crate::elements::*;
    pub use crate::forms::*;
    pub use crate::navigation::*;
    pub use crate::feedback::*;
    pub use crate::layouts::*;
    pub use crate::effects::*;
}
