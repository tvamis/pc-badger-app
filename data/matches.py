# 1 - get_match_data: ask the user for one match's details
def get_match_data():
    match = {
        # 2 - The teams, date and competition
        "home_team": input("Enter home team name: "),
        "away_team": input("Enter away team name: "),
        "date": input("Enter match date (DD-MM-YYYY): "),
        "competition": input("Enter competition/league: "),
        # 3 - The toss
        "toss_won_by": input("Which team won the toss? "),
        "toss_win_choice": input("Did they choose to bat or bowl first? (batting/bowling): ").strip().lower(),
        # 4 - Who batted and bowled in each innings
        "batting_first_team": input("Which team batted first? "),
        "bowling_first_team": input("Which team bowled first? "),
        "batting_second_team": input("Which team batted second? "),
        "bowling_second_team": input("Which team bowled second? "),
        # 5 - The result
        "result": input("Enter match result: "),
    }
    # 6 - Give the finished match back to whoever called it
    return match