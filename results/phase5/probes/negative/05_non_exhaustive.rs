enum Token { Num(u32), Word }
fn score(token: Token) -> u32 {
    match token {
        Token::Num(n) => n,
    }
}
fn main() { println!("{}", score(Token::Word)); }
