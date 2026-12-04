use std::fs;

use serde::Deserialize;

/* serde is the library that turns JSON into a struct, each JSON key fills the same struct field with the same name. */
#[derive(Deserialize)]
struct MatchData {
    opponent: String,
    runs: u32,
    wickets: u32,
    }

// main checks that the json file is ready, if so then it displays the data in the 'Ok println!' but if not then it will Err.    
fn main() {

    match fs::read_to_string("match.json"){
    Ok(text) => match serde_json::from_str::<MatchData>(&text) {
        Ok(match_data) => println!("{} have currently scored {} at {} down", match_data.opponent, match_data.runs, match_data.wickets),
        Err(e) => println!("The JSON could not be read: {}", e),
        }
    Err(e) => println!("File could not be read: {}", e)
    }
}