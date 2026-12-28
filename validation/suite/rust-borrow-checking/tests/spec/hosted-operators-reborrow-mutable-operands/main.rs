// An operator reborrows an operand of type `&mut T`, as a method call does its
// arguments: the reference is usable again once the result is not.
use std::ops::{AddAssign, Mul};

struct Field(u32);
struct Factor(u32);

impl<'b> Mul<&'b mut Field> for Factor {
    type Output = &'b mut Field;
    fn mul(self, field: &'b mut Field) -> &'b mut Field {
        field.0 *= self.0;
        field
    }
}

impl<'b> AddAssign<&'b mut Field> for Field {
    fn add_assign(&mut self, field: &'b mut Field) {
        self.0 += field.0;
        field.0 = 0;
    }
}

fn scale(field: &mut Field) -> u32 {
    let scaled = Factor(3) * field;
    scaled.0 += 1;
    #[cfg(not(result_live))]
    {
        (Factor(2) * field).0 += 1;
        field.0
    }
    #[cfg(result_live)]
    {
        field.0 = 7;
        scaled.0
    }
}

fn drain(total: &mut Field, field: &mut Field) {
    *total += field;
    field.0 += 5;
    *total += field;
}

fn append(mut text: String, part: &mut String) -> String {
    text += part;
    part.clear();
    let text = text + part;
    part.push('!');
    text + part
}

fn main() {
    let mut field = Field(4);
    println!("{}", scale(&mut field));
    let mut total = Field(0);
    drain(&mut total, &mut field);
    println!("{} {}", total.0, field.0);
    let mut part = String::from(" and more");
    println!("{} {part}", append("some".to_owned(), &mut part));
}
