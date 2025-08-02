use crate::localization::Localization;
use eframe::egui::Color32;

pub fn calculate_strength_score(password: &str) -> u8 {
    let mut score = 0u8;
    let char_count = password.chars().count(); // Use chars().count() for Unicode

    // Length scoring
    score += match char_count {
        0..=6 => 0,
        7..=9 => 10,
        10..=12 => 20,
        13..=16 => 30,
        _ => 40,
    };

    // Character variety
    if password.chars().any(|c| c.is_lowercase()) {
        score += 10;
    }
    if password.chars().any(|c| c.is_uppercase()) {
        score += 10;
    }
    if password.chars().any(|c| c.is_numeric()) {
        score += 10;
    }
    if password
        .chars()
        .any(|c| "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(c))
    {
        score += 20;
    }

    // Complexity bonus
    let char_types = [
        password.chars().any(|c| c.is_lowercase()),
        password.chars().any(|c| c.is_uppercase()),
        password.chars().any(|c| c.is_numeric()),
        password
            .chars()
            .any(|c| "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(c)),
    ]
    .iter()
    .filter(|&&x| x)
    .count();

    if char_types >= 3 {
        score += 10;
    }

    score.min(100)
}

pub fn strength_to_text(score: u8, localization: &Localization) -> (String, Color32) {
    let (key, color) = match score {
        0..=20 => ("very_weak", Color32::from_rgb(220, 53, 69)),
        21..=40 => ("weak", Color32::from_rgb(253, 126, 20)),
        41..=60 => ("fair", Color32::from_rgb(255, 193, 7)),
        61..=80 => ("good", Color32::from_rgb(25, 135, 84)),
        _ => ("excellent", Color32::from_rgb(13, 110, 253)),
    };
    (localization.get(key), color)
}
