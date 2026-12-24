fn main() {
    let a = String::from("hi");
    let b = a.clone();
    println!("{a} {b}");

    let c = String::from("hi");
    {
    let d = &c;
    println!("{d}");   
    }
    println!("{c}");
}
