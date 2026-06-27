pub fn tic_tac_toe(t: [[char; 3]; 3]) -> String {
    if horizontal('O', t) || vertical('O', t) || diagonals('O', t) {
        "player O won".to_string()
    } else if horizontal('X', t) || vertical('X', t) || diagonals('X', t) {
        "player X won".to_string()
    } else {
        "tie".to_string()
    }
}

pub fn diagonals(player: char, table: [[char; 3]; 3]) -> bool {
    (table[0][0] == player && table[1][1] == player && table[2][2] == player)
        || (table[0][2] == player && table[1][1] == player && table[2][0] == player)
}
pub fn horizontal(player: char, table: [[char; 3]; 3]) -> bool {
    // t.iter().any(|r| r.iter().all(|&c| c == p))
    for row in table {
        if row[0] == player && row[1] == player && row[2] == player { return true; }
    }
    false
}

pub fn vertical(player: char, table: [[char; 3]; 3]) -> bool {
    // (0..3).any(|c| (0..3).all(|r| t[r][c] == p))
    for col in 0..3 {
        if table[0][col] == player
            && table[1][col] == player
            && table[2][col] == player
        {
            return true;
        }
    }
    false
}
