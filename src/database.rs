use std::sync::{LazyLock, Mutex};
use rusqlite::{Connection, Result};

static DB: LazyLock<Mutex<Connection>> = LazyLock::new(|| {
    let conn = Connection::open("data/words.db").expect("failed to open SQLite database");
    Mutex::new(conn)
});

pub fn init() -> Result<()> {
    let conn = DB.lock().expect("DB mutex poisoned");

    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS words (
            word TEXT PRIMARY KEY
        );

        CREATE TABLE IF NOT EXISTS connections (
            word1 TEXT NOT NULL,
            word2 TEXT NOT NULL,
            PRIMARY KEY (word1, word2),
            FOREIGN KEY (word1) REFERENCES words(word) ON DELETE CASCADE,
            FOREIGN KEY (word2) REFERENCES words(word) ON DELETE CASCADE
        );
        ",
    )?;

    Ok(())
}

pub fn get_all_words() -> Result<Vec<String>> {
    let conn = DB.lock().expect("DB mutex poisoned");

    let mut statement = conn.prepare("SELECT word FROM words ORDER BY word ASC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;

    let words = rows.collect::<Result<Vec<String>>>()?;
    Ok(words)
}

fn capitalize(word: &String) -> String {
    let mut chars = word.chars();
    match chars.next() {
        None => String::new(),
        Some(first_char) => {
            let mut result: String = first_char.to_uppercase().collect();
            result.push_str(chars.as_str());
            result
        }
    }
}

pub fn add_word(word: &String) -> Result<()> {
    let conn = DB.lock().expect("DB mutex poisoned");

    let word = capitalize(word);
    
    conn.execute(
        "INSERT OR IGNORE INTO words (word) VALUES (?1)",
        [word],
    )?;

    Ok(())
}

pub fn remove_word(word: &String) -> Result<()> {
    let conn = DB.lock().expect("DB mutex poisoned");

    conn.execute(
        "DELETE FROM words WHERE word = ?1",
        [word],
    )?;

    Ok(())
}

/// This function adds the 2 words in the words table if they don't exist
pub fn connect_words(word1: &String, word2: &String) -> Result<()> {
    add_word(word1)?;
    add_word(word2)?;

    let conn = DB.lock().expect("DB mutex poisoned");

    let word1 = capitalize(word1);
    let word2 = capitalize(word2);

    conn.execute(
        "INSERT OR IGNORE INTO connections (word1, word2) VALUES (?1, ?2)",
        [word1, word2],
    )?;

    Ok(())
}

pub fn find_connections(word: &str) -> Result<Vec<String>> {
    let conn = DB.lock().expect("DB mutex poisoned");

    let mut statement = conn.prepare(
        "
        SELECT word2 AS connected_word
        FROM connections
        WHERE word1 = ?1
        UNION
        SELECT word1 AS connected_word
        FROM connections
        WHERE word2 = ?1
        ORDER BY connected_word ASC
        ",
    )?;

    let rows = statement.query_map([word], |row| row.get::<_, String>(0))?;

    let words = rows.collect::<Result<Vec<String>>>()?;
    
    Ok(words)
}
