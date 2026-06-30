use derive_example::*;
use hexify::format_hex;

// based on examples from https://bsonspec.org/faq.html

#[derive(ToBsonDocument, Debug)]
pub struct HelloWorld {
    hello: String,
}

#[derive(ToBsonDocument, Debug)]
pub struct BSONDoc {
    bson: BSON,
}

#[derive(ToBsonDocument, Debug)]
pub struct BSON(String, f64, i32);

fn main() {
    {
        let form = HelloWorld {
            hello: "world".to_owned(),
        };

        println!("{form:?}");

        let bson = form.to_bson_document();
        let hex_str = format_hex(bson.as_ref());
        println!("{hex_str}");
    }

    println!();

    {
        let form = BSONDoc {
            bson: BSON("awesome".to_owned(), 5.05, 1986),
        };

        println!("{form:?}");

        let bson = form.to_bson_document();
        let hex_str = format_hex(bson.as_ref());
        println!("{hex_str}");
    }
}
