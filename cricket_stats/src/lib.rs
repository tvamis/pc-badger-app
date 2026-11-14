pub fn runs_needed(target: u32, scored: u32) -> Result<u32, String> {
    if target > scored {
        Ok(target - scored)
    } else {
        Err(String::from("They chased it down to win!"))
    }
}

pub fn required_rate(target: u32, scored: u32, overs_left: u32) -> Result<u32, String> {
    let runs = runs_needed(target, scored)?;
    Ok(runs / overs_left)
}

pub fn top_score(innings: u32, best: u32) -> Option<u32> {
    match innings {
        0 => None,
        _ => Some(best),
    }
}
pub struct Innings {
    pub runs: u32,
    pub out: bool,
}

pub fn batting_average(innings: &[Innings]) -> Option<f64> {
    let total: u32 = innings.iter().map(|i| i.runs).sum();
    let outs = innings.iter().filter(|i| i.out).count();

    if outs == 0 {
        return None;
    }
    Some(total as f64 / outs as f64)
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn runs_needed_gives_the_gap() {
        assert_eq!(runs_needed(150, 120), Ok(30));
    }
    #[test]
    fn runs_needed_chased_down() {
        assert_eq!(
            runs_needed(120, 150),
            Err(String::from("They chased it down to win!"))
        );
    }
    #[test]
    fn required_rate_live_game() {
        assert_eq!(required_rate(200, 100, 20), Ok(5));
    }
    #[test]
    fn required_rate_finished_game() {
        assert_eq!(
            required_rate(200, 201, 5),
            Err(String::from("They chased it down to win!"))
        );
    }
    #[test]
    fn top_score_more_than_one_game() {
        assert_eq!(top_score(10, 172), Some(172));
    }
    #[test]
    fn top_score_no_games_played() {
        assert_eq!(top_score(0, 0), None);
    }
    #[test]
    fn batter_final_average_one_out() {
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
        let innings = vec![Innings {
            runs: 25,
            out: false,
        }];
        assert_eq!(batting_average(&innings), None);
    }
}
