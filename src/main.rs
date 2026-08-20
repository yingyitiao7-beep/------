use std::io;

fn naqi(n:u32) -> Result<u64, String> {
    match n {
        0 => Ok(0),
        1 => Ok(1),
        _ => {
            let a = naqi(n-1)?;
            let b = naqi(n-2)?;
            Ok(a+b)
        }
    }
}

fn main(){
    let mut a = String::new();
    io::stdin().read_line(&mut a).expect("失败");

    let b = match a.trim().parse(){
        Ok(num) => num,
        Err(_) => {
            println!("错误");
            return;
        }
    };

    match naqi(b){
        Ok(o) => println!("{} = {}",b ,o),
        Err(e) => println!("{}", e),
    } 
}