enum Token { Num(u32), Word }
fn score(token: Token) -> u32 {
    match token {
        Token::Num(n) => n,
        Token::Word => 1,
    }
}
fn main() { println!("{}", score(Token::Num(4)) + score(Token::Word)); }
