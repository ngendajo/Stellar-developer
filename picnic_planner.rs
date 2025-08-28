fn main() {
    //Task1
    let chips:i32=12;
    println!("I eat {} chips.",chips);
    //Task2
    let orange_juice:f64=2.7;
    println!("I drink {} litres of Orange Juice.",orange_juice);
    //Task 3
    let delta_kite:bool=true;
    if delta_kite{
        println!("very stable and easy to fly.");
    }else{
        println!("not stable.");
    }
    //Task 4
    let first_latter:char='J';
    println!("My name start with latter {}.",first_latter);
    //Task 5
    let meal=("rice",4,2.5);
    println!("My meal contains: Food={}, Fruits={} Orange, and Drink={} litres of juice.",meal.0, meal.1,meal.2);
    //Task 6
    let coleagues=["Alice","Boy","Fils"];
    println!("My best friend {} comes in picnic.",coleagues[0]);
    //Task 7
    let mut keke:i32=6;
    println!("Before eating I had {} kekes.",keke);
    keke=keke-3;
    println!("After eating I have {} kekes.",keke);
    //Task 8
    let juice:f64=3.34;
    println!("In my young age I was able to drink {} litles of juice.",juice);
    let juice:f64=juice+0.5;
    println!("But now I can drink {} litle of juice.",juice);
}
