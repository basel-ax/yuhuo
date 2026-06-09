use enigo::{Enigo, Key, Keyboard, Settings};

pub fn simulate_key_press(key: char) -> anyhow::Result<()> {
    let mut enigo = Enigo::new(&Settings::default())?;
    let enigo_key = char_to_enigo_key(key)?;
    enigo.key(enigo_key, enigo::Direction::Click)?;
    tracing::event!(
        tracing::Level::INFO,
        event.name = "input.keypress",
        input_key = key.to_string(),
    );
    Ok(())
}

fn char_to_enigo_key(c: char) -> anyhow::Result<Key> {
    Ok(match c {
        'a'..='z' | 'A'..='Z' | '0'..='9' => Key::Unicode(c),
        ' ' => Key::Space,
        '\n' => Key::Return,
        '\t' => Key::Tab,
        '!' => Key::Unicode('!'),
        '?' => Key::Unicode('?'),
        '.' => Key::Unicode('.'),
        ',' => Key::Unicode(','),
        ':' => Key::Unicode(':'),
        ';' => Key::Unicode(';'),
        '"' => Key::Unicode('"'),
        '\'' => Key::Unicode('\''),
        '(' => Key::Unicode('('),
        ')' => Key::Unicode(')'),
        '[' => Key::Unicode('['),
        ']' => Key::Unicode(']'),
        '{' => Key::Unicode('{'),
        '}' => Key::Unicode('}'),
        '<' => Key::Unicode('<'),
        '>' => Key::Unicode('>'),
        '/' => Key::Unicode('/'),
        '\\' => Key::Unicode('\\'),
        '|' => Key::Unicode('|'),
        '@' => Key::Unicode('@'),
        '#' => Key::Unicode('#'),
        '$' => Key::Unicode('$'),
        '%' => Key::Unicode('%'),
        '^' => Key::Unicode('^'),
        '&' => Key::Unicode('&'),
        '*' => Key::Unicode('*'),
        '-' => Key::Unicode('-'),
        '_' => Key::Unicode('_'),
        '+' => Key::Unicode('+'),
        '=' => Key::Unicode('='),
        '~' => Key::Unicode('~'),
        '`' => Key::Unicode('`'),
        _ => anyhow::bail!("unsupported key character: '{c}'"),
    })
}
