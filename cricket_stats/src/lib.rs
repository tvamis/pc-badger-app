//! cricket_stats: the PC Badger App's stats engine, cricket functions with tests.

// HashMap (a lookup table of name -> value) is used by total_runs in step 6.
use std::collections::HashMap;

/// 1 - runs_needed: how many runs are left
pub fn runs_needed(target: u32, scored: u32) -> Result<u32, String> {
    if target > scored {
        Ok(target - scored)
    } else {
        Err(String::from("They chased it down to win!"))
    }
}

/// 2 - required_rate: runs needed per over
pub fn required_rate(target: u32, scored: u32, overs_left: u32) -> Result<u32, String> {
    let runs = runs_needed(target, scored)?;
    Ok(runs / overs_left)
}

/// 3 - top_score: a top score, or nothing yet
pub fn top_score(innings: u32, best: u32) -> Option<u32> {
    match innings {
        0 => None,
        _ => Some(best),
    }
}

/// 4 - Innings: one trip to the crease
pub struct Innings {
    pub runs: u32,
    pub out: bool,
}

/// 5 - batting_average: runs divided by times out
pub fn batting_average(innings: &[Innings]) -> Option<f64> {
    let total: u32 = innings.iter().map(|i| i.runs).sum();
    let outs = innings.iter().filter(|i| i.out).count();

    if outs == 0 {
        return None;
    }
    Some(total as f64 / outs as f64)
}

/// 6 - total_runs: add up each batter's runs
pub fn total_runs(innings: &[(String, u32)]) -> HashMap<String, u32> {
    let mut totals: HashMap<String, u32> = HashMap::new();
    for (name, runs) in innings {
        *totals.entry(String::from(name)).or_insert(0) += runs;
    }
    totals
}

/// 7 - The test module
#[cfg(test)]
mod test {
    use super::*;

    // 8 - The tests: both sides of every function, and total_runs
    #[test]
    fn runs_needed_gives_the_gap() {
        // 150 - 120 leaves 30 to get.
        assert_eq!(runs_needed(150, 120), Ok(30));
    }
    #[test]
    fn runs_needed_chased_down() {
        // 150 is past the 120 target, so it's the Err message.
        assert_eq!(
            runs_needed(120, 150),
            Err(String::from("They chased it down to win!"))
        );
    }
    #[test]
    fn required_rate_live_game() {
        // 100 runs needed over 20 overs is 5 per over.
        assert_eq!(required_rate(200, 100, 20), Ok(5));
    }
    #[test]
    fn required_rate_finished_game() {
        // runs_needed gives Err, ? passes it back before the divide.
        assert_eq!(
            required_rate(200, 201, 5),
            Err(String::from("They chased it down to win!"))
        );
    }
    #[test]
    fn top_score_more_than_one_game() {
        // 10 innings isn't 0, so it's Some(172).
        assert_eq!(top_score(10, 172), Some(172));
    }
    #[test]
    fn top_score_no_games_played() {
        // 0 innings means no top score yet, so None.
        assert_eq!(top_score(0, 0), None);
    }
    #[test]
    fn batter_final_average_one_out() {
        // 50 + 30 + 10 = 90 runs, out once, so 90 / 1 = 90.0.
        let innings = vec![
            Innings {
                runs: 50,
                out: false,
            },
            Innings {
                runs: 30,
                out: false,
            },
            Innings {
                runs: 10,
                out: true,
            },
        ];
        assert_eq!(batting_average(&innings), Some(90.0));
    }
    #[test]
    fn batter_final_average_not_out() {
        // Never out, so there's nothing to divide by: None.
        let innings = vec![Innings {
            runs: 25,
            out: false,
        }];
        assert_eq!(batting_average(&innings), None);
    }
    #[test]
    fn tom_total_runs() {
        // Tom's 54 + 12 = 66. Sam's 20 is kept under Sam, not added to Tom.
        let innings = [
            (String::from("Tom"), 54),
            (String::from("Sam"), 20),
            (String::from("Tom"), 12),
        ];
        let totals = total_runs(&innings);
        assert_eq!(totals.get("Tom"), Some(&66));
    }
}
