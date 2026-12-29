#![deny(warnings)]
#![allow(unexpected_cfgs)]

trait Source {
    type Item;
    type List;

    fn first(&self) -> Self::Item;
    fn all(&self) -> Self::List;
}

trait Counted: Source {
    fn count(&self) -> usize;
}

enum Text {
    Item(u8),
    Other,
}

impl Source for Text {
    type Item = u8;
    #[cfg(in_a_member)]
    type List = [Self::Item; 2];
    #[cfg(not(in_a_member))]
    type List = [<Self as Source>::Item; 2];

    #[cfg(in_a_result)]
    fn first(&self) -> Self::Item {
        0
    }

    // A qualified path names the associated type. In an expression or a
    // pattern, `Self::Item` is the variant.
    #[cfg(not(in_a_result))]
    fn first(&self) -> <Self as Source>::Item {
        match self {
            Self::Item(value) => *value,
            Self::Other => 0,
        }
    }

    #[expect(ambiguous_associated_items)]
    fn all(&self) -> Self::List {
        #[cfg(in_a_body)]
        #[warn(ambiguous_associated_items)]
        let _: Self::Item = 0;
        #[cfg(as_a_path)]
        #[deny(ambiguous_associated_items)]
        let _ = Self::Item::MAX;
        let item: Self::Item = 1;
        [self.first(), item]
    }
}

impl Counted for Text {
    fn count(&self) -> usize {
        #[cfg(of_a_supertrait)]
        let _: Self::Item = 0;
        self.all().len()
    }
}

// `&Text` is no enum.
impl Source for &Text {
    type Item = u16;
    type List = Vec<Self::Item>;

    fn first(&self) -> Self::Item {
        u16::from((**self).first())
    }

    fn all(&self) -> Self::List {
        vec![self.first(); 3]
    }
}

fn main() {
    let text = Text::Item(4);
    println!("{:?} {} {:?}", text.all(), text.count(), (&&text).all());
    println!("{}", Text::Other.first());
}
