// 関数には引数を渡すことができます。

fn main() {
    let x = "world";
    hello(x); // Hello, world! と表示されるようにしてください。
}

fn hello(x: &str) {
    println!("Hello, {x}!");
}
