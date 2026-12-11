use std::io;
use rand::Rng; //导入随机数生成器
use std::cmp::Ordering; //导入比较模块
fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {


        println!("Please input your guess.");

        let mut guess = String::new(); //创建一个可变的字符串变量
        io::stdin()
        .read_line(&mut guess) //读取用户输入
        .expect("Failed to read line"); //处理错误
        println!("You guessed: {}", guess);

        let guess: u32 =match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please type a valid number!");
                continue;
            }
        };//将字符串转换为数字
        //shadowing: 重新声明一个同名变量，类型为u32
        match guess.cmp(&secret_number)  {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too large!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            },
        }
    }  
}
