// Every impl must show that its `Page` can be cloned. For a page made of
// `S::Row`, only a clause on that associated type can show it, either of
// the whole impl or of the one definition.

trait Source {
    type Row;
    fn rows(&self) -> &[Self::Row];
}

struct Names(Vec<String>);

impl Source for Names {
    type Row = String;
    fn rows(&self) -> &[String] {
        &self.0
    }
}

trait Pages {
    type Page<'a>: Clone
    where
        Self: 'a;
    fn page(&self, at: usize) -> Self::Page<'_>;
}

struct Copied<S>(S);

impl<S: Source> Pages for Copied<S>
where
    S::Row: Clone,
{
    type Page<'a>
        = (usize, Option<S::Row>)
    where
        Self: 'a;
    fn page(&self, at: usize) -> Self::Page<'_> {
        (at, self.0.rows().get(at).cloned())
    }
}

trait Collect {
    type Into<S: Source>: Clone
    where
        S::Row: Clone;
    fn collect<S: Source>(source: &S) -> Self::Into<S>
    where
        S::Row: Clone;
}

struct Reversed;

impl Collect for Reversed {
    type Into<S: Source>
        = Vec<S::Row>
    where
        S::Row: Clone;
    fn collect<S: Source>(source: &S) -> Vec<S::Row>
    where
        S::Row: Clone,
    {
        source.rows().iter().rev().cloned().collect()
    }
}

fn twice<P: Pages>(pages: &P, at: usize) -> [P::Page<'_>; 2] {
    let page = pages.page(at);
    [page.clone(), page]
}

fn main() {
    let copied = Copied(Names(vec!["ada".into(), "lin".into()]));
    println!("{:?}", twice(&copied, 1));
    println!("{:?}", twice(&copied, 2));
    println!("{:?}", Reversed::collect(&copied.0).clone());
}
