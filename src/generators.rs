use crate::models::PasswordOptions;
use rand::Rng;

pub fn gen_password(length: usize, keyword: &str, options: &PasswordOptions) -> String {
    let mut rng = rand::rng();

    if options.use_custom_charset && !options.custom_charset.is_empty() {
        let chars: Vec<char> = options.custom_charset.chars().collect();
        if chars.is_empty() {
            return String::new();
        }

        let keyword_chars = keyword.chars().count();
        let remaining_length = length.saturating_sub(keyword_chars);

        let mut password: String = (0..remaining_length)
            .map(|_| chars[rng.random_range(0..chars.len())])
            .collect();

        if !keyword.is_empty() && keyword_chars < length {
            let insert_pos = if password.is_empty() {
                0
            } else {
                rng.random_range(0..=password.chars().count())
            };

            // Insert keyword at character boundary
            let mut chars: Vec<char> = password.chars().collect();
            let keyword_chars: Vec<char> = keyword.chars().collect();
            chars.splice(insert_pos..insert_pos, keyword_chars);
            password = chars.into_iter().collect();
        }
        return password;
    }

    let mut charset = String::new();
    let lowercase = "abcdefghijklmnopqrstuvwxyz";
    let uppercase = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let numbers = "0123456789";
    let symbols = "!@#$%^&*()_+-=[]{}|;:,.<>?";

    if options.include_lowercase {
        charset.push_str(lowercase);
    }
    if options.include_uppercase {
        charset.push_str(uppercase);
    }
    if options.include_numbers {
        charset.push_str(numbers);
    }
    if options.include_symbols {
        charset.push_str(symbols);
    }

    if options.exclude_ambiguous {
        charset = charset.chars().filter(|&c| !"0O1lI".contains(c)).collect();
    }

    if options.exclude_similar {
        charset = charset
            .chars()
            .filter(|&c| !"il1Lo0O".contains(c))
            .collect();
    }

    if charset.is_empty() {
        charset = lowercase.to_string();
    }

    let chars: Vec<char> = charset.chars().collect();
    let keyword_chars = keyword.chars().count();
    let remaining_length = length.saturating_sub(keyword_chars);

    let mut password: String = (0..remaining_length)
        .map(|_| chars[rng.random_range(0..chars.len())])
        .collect();

    // Insert keyword at character boundary
    if !keyword.is_empty() && keyword_chars < length {
        let insert_pos = if password.is_empty() {
            0
        } else {
            rng.random_range(0..=password.chars().count())
        };

        let mut password_chars: Vec<char> = password.chars().collect();
        let keyword_chars_vec: Vec<char> = keyword.chars().collect();
        password_chars.splice(insert_pos..insert_pos, keyword_chars_vec);
        password = password_chars.into_iter().collect();
    }

    password
}

pub fn generate_passphrase(word_count: usize, separator: &str, capitalize: bool) -> String {
    // Vietnamese and English words
    let words = [
        // English words
        "apple",
        "bridge",
        "castle",
        "dragon",
        "eagle",
        "forest",
        "guitar",
        "house",
        "island",
        "jungle",
        "kitten",
        "lemon",
        "mountain",
        "ninja",
        "ocean",
        "piano",
        "queen",
        "river",
        "sunset",
        "tiger",
        "umbrella",
        "village",
        "wizard",
        "xylophone",
        "yellow",
        "zebra",
        "anchor",
        "balloon",
        "camera",
        "diamond",
        "elephant",
        "firefly",
        "garden",
        "hammer",
        "iceberg",
        "jacket",
        "keyboard",
        "lighthouse",
        "magnet",
        "notebook",
        "orange",
        "penguin",
        "quilt",
        "robot",
        "sandwich",
        "telescope",
        "unicorn",
        "volcano",
        "waterfall",
        "crystal",
        "butterfly",
        "thunder",
        "rainbow",
        "shadow",
        "whisper",
        "phoenix",
        "silver",
        "golden",
        "mystic",
        "cosmic",
        "stellar",
        "lunar",
        "solar",
        "arctic",
        "tropical",
        "meadow",
        "breeze",
        "storm",
        "cloud",
        "spark",
        "flame",
        "frost",
        // Vietnamese words (safe ASCII transliterations)
        "hoa",
        "cay",
        "nui",
        "bien",
        "mat",
        "nam",
        "dem",
        "sang",
        "chieu",
        "toi",
        "xanh",
        "do",
        "vang",
        "tim",
        "hong",
        "den",
        "trang",
        "gao",
        "com",
        "nuoc",
        "lua",
        "gio",
        "mua",
        "nang",
        "may",
        "sao",
        "trang",
        "dao",
        "rung",
        "song",
        "ho",
        "canh",
        "dong",
        "lang",
        "pho",
        "duong",
        "nha",
        "cua",
        "ban",
        "ghe",
        "giuong",
        "tu",
        "bep",
        "vuon",
        "hoa",
        "la",
        "canh",
        "qua",
        "trai",
        "rau",
    ];

    let mut rng = rand::rng();
    let selected_words: Vec<&str> = (0..word_count)
        .map(|_| words[rng.random_range(0..words.len())])
        .collect();

    if capitalize {
        selected_words
            .iter()
            .map(|word| {
                let mut chars: Vec<char> = word.chars().collect();
                if let Some(first) = chars.first_mut() {
                    *first = first.to_uppercase().next().unwrap_or(*first);
                }
                chars.into_iter().collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(separator)
    } else {
        selected_words.join(separator)
    }
}

pub fn generate_pattern_password(pattern: &str) -> String {
    let mut rng = rand::rng();
    pattern
        .chars()
        .map(|c| match c {
            'L' => (b'A' + rng.random_range(0..26)) as char,
            'l' => (b'a' + rng.random_range(0..26)) as char,
            'd' => (b'0' + rng.random_range(0..10)) as char,
            's' => "!@#$%^&*".chars().nth(rng.random_range(0..8)).unwrap(),
            _ => c,
        })
        .collect()
}

pub fn generate_memorable_password(length: usize) -> String {
    let consonants = "bcdfghjklmnpqrstvwxyz";
    let vowels = "aeiou";
    let numbers = "0123456789";
    let symbols = "!@#$%";

    let mut rng = rand::rng();
    let mut password = String::new();

    // Generate pronounceable part
    let syllables = length / 3;
    for _ in 0..syllables {
        password.push(
            consonants
                .chars()
                .nth(rng.random_range(0..consonants.len()))
                .unwrap(),
        );
        password.push(vowels.chars().nth(rng.random_range(0..vowels.len())).unwrap());
    }

    // Add numbers and symbols
    while password.chars().count() < length {
        if rng.random_bool(0.7) {
            password.push(
                numbers
                    .chars()
                    .nth(rng.random_range(0..numbers.len()))
                    .unwrap(),
            );
        } else {
            password.push(
                symbols
                    .chars()
                    .nth(rng.random_range(0..symbols.len()))
                    .unwrap(),
            );
        }
    }

    // Truncate to exact length (character-wise)
    let chars: Vec<char> = password.chars().take(length).collect();
    chars.into_iter().collect()
}
