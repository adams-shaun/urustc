//! A lifetime left out of an associated constant's type is `'static`, even
//! when the trait or the implementation has a lifetime of its own.
struct Label<'a>(&'a str);

trait Unit<'a> {
    const NAME: &str;
    const SHORT: Label<'_>;
    const SCALE: Option<&u32> = None;

    fn convert(&self, reading: &'a str) -> String;
}

struct Celsius<'a> {
    station: &'a str,
}

impl<'a> Unit<'a> for Celsius<'a> {
    const NAME: &str = "degree Celsius";
    const SHORT: Label<'_> = Label("°C");
    const SCALE: Option<&u32> = Some(&10);

    fn convert(&self, reading: &'a str) -> String {
        format!("{}: {reading} {}", self.station, Self::SHORT.0)
    }
}

impl<'a> Celsius<'a> {
    const LIMITS: &[(&str, i32)] = &[("frost", 0), ("heat", 35)];

    fn station(&self) -> &'a str {
        self.station
    }
}

fn kept(name: &'static str) -> &'static str {
    name
}

fn names<'a, U: Unit<'a>>(_: &U) -> (&'static str, Option<&'static u32>) {
    (U::NAME, U::SCALE)
}

fn main() {
    let station = String::from("north pier");
    let limits: &'static [(&'static str, i32)];
    let name;
    {
        let unit = Celsius { station: &station };
        println!("{} / {}", unit.convert("12.5"), unit.station());
        name = names(&unit);
        limits = Celsius::LIMITS;
    }
    drop(station);
    println!("{} {:?} {limits:?}", kept(name.0), name.1);
}
