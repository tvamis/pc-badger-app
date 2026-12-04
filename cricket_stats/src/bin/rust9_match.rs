//! rust9_match: reads a match score from match.json and prints a one-line summary.

use std::fs;

use serde::Deserialize;

/// 1 - MatchData: a struct that serde fills from JSON
#[derive(Deserialize)]
struct MatchData {
    opponent: String,
    runs: u32,
    wickets: u32,
}

/// 2 - Reading match.json in main
fn main() {
    match fs::read_to_string("match.json") {
        // 3 - Turning the JSON into a MatchData
        Ok(text) => match serde_json::from_str::<MatchData>(&text) {
            Ok(match_data) => println!(
                "{} have currently scored {} at {} down",
                match_data.opponent, match_data.runs, match_data.wickets
            ),
            Err(e) => println!("The JSON could not be read: {}", e),
        },
        Err(e) => println!("File could not be read: {}", e),
    }
}
