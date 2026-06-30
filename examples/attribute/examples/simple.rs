use attribute_example::schema;

#[schema]
pub mod schema {
    #[schema(row)]
    #[derive(Debug, Default)]
    pub struct Foo {
        pub a: i32,
        pub b: i32,
        pub c: i32,
    }

    #[schema(table(row = Foo, pk = a))]
    pub struct FoosByA;
}

fn main() {
    let foo = schema::FoosByA::find_by_a(32);
    println!("{foo:?}");
}
