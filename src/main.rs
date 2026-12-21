use std::io;
use rand::RngExt;
use std::cmp::Ordering;

fn main(){

loop{
  let secret_number = rand::rng().random_range(1..=1000);
 println!("guess a number");
 let mut guess = String::new();

 io::stdin()
  .read_line(&mut guess)
  .expect("failed to read line");
let guess: u32= match guess.trim().parse(){
  Ok(num)=>num,
  Err(_)=>continue,
};

  println!("your guess:{guess}");

  match guess.cmp(&secret_number){
    Ordering::Less => println!("TOO SMALL!"),
    Ordering::Greater => println!("TOO LARGE"),
    Ordering::Equal => {println!("You win!..yayyy!");
    break;}
  }}
}