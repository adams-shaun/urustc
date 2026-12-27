use tools::Named;

struct Client(u32);

impl Named for Client {
    fn name(&self) -> String {
        format!("client {}", self.0)
    }
}

fn main() {
    println!("{} {}", tools::largest(&[3, 9, 4]), tools::largest(&['p', 'c']));
    println!("{}", tools::area(7));
    println!("{}", tools::shout!("loud"));
    println!("{:?} {}", tools::STEPS.map(|step| step(9)), (tools::LAST)(5));
    let mut counted = tools::count(3);
    println!("{:?} {counted}", counted.next());
    println!("{}", counted.sum::<u32>());
    println!("{:?}", tools::boxed(3).collect::<Vec<_>>());
    println!("{}", Client(4).title());
    println!("{}", tools::width(&["a", "bird", "saw"]));
}
