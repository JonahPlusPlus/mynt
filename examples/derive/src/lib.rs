use bytes::{BufMut, Bytes, BytesMut};

pub use derive_example_macros::ToBsonDocument;

pub trait ToBsonDocument {
    const IS_ARRAY: bool;

    fn to_bson_document(&self) -> Bytes;
}

pub struct DocumentBuilder {
    out: BytesMut,
}

impl DocumentBuilder {
    pub fn new() -> Self {
        let mut out = BytesMut::new();
        out.put_i32_le(0);

        Self { out }
    }

    pub fn add_element<T: WriteBsonElement>(mut self, name: &str, element: &T) -> Self {
        element.write(name, &mut self.out);
        self
    }

    pub fn build(mut self) -> Bytes {
        self.out.put_u8(0);
        let len = self.out.len() as i32;
        self.out[0..4].copy_from_slice(&len.to_le_bytes());
        self.out.freeze()
    }
}

mod private {
    pub trait Sealed {}

    impl Sealed for f64 {}
    impl Sealed for String {}
    impl<T> Sealed for T where T: super::ToBsonDocument {}
    impl<T> Sealed for Vec<T> where T: super::WriteBsonElement {}
    impl Sealed for Vec<u8> {}
    impl Sealed for bool {}
    impl Sealed for () {}
    impl Sealed for i32 {}
    impl Sealed for i64 {}
}

pub trait WriteBsonElement: private::Sealed {
    fn write(&self, name: &str, out: &mut BytesMut);
}

fn write_e_name(name: &str, out: &mut BytesMut) {
    out.extend(name.as_bytes());
    out.put_u8(0);
}

impl WriteBsonElement for f64 {
    fn write(&self, name: &str, out: &mut BytesMut) {
        out.put_i8(1);
        write_e_name(name, out);

        out.put_f64_le(*self);
    }
}

impl WriteBsonElement for String {
    fn write(&self, name: &str, out: &mut BytesMut) {
        out.put_i8(2);
        write_e_name(name, out);

        out.put_i32_le(self.len() as i32 + 1);
        out.extend(self.as_bytes());
        out.put_u8(0);
    }
}

impl<T> WriteBsonElement for T
where
    T: ToBsonDocument,
{
    fn write(&self, name: &str, out: &mut BytesMut) {
        if T::IS_ARRAY {
            out.put_i8(4);
        } else {
            out.put_i8(3);
        }

        write_e_name(name, out);

        let doc = self.to_bson_document();
        out.extend(doc);
    }
}

impl<T> WriteBsonElement for Vec<T>
where
    T: WriteBsonElement,
{
    fn write(&self, name: &str, out: &mut BytesMut) {
        out.put_i8(4);
        write_e_name(name, out);

        let mut builder = DocumentBuilder::new();
        for (i, element) in self.iter().enumerate() {
            builder = builder.add_element(&i.to_string(), element);
        }

        let doc = builder.build();
        out.extend(doc);
    }
}

impl WriteBsonElement for Vec<u8> {
    fn write(&self, name: &str, out: &mut BytesMut) {
        out.put_i8(5);
        write_e_name(name, out);

        out.put_i32_le(self.len() as i32);
        out.put_u8(0);
        out.extend(self);
    }
}

impl WriteBsonElement for bool {
    fn write(&self, name: &str, out: &mut BytesMut) {
        out.put_i8(8);
        write_e_name(name, out);
        out.put_u8(*self as u8);
    }
}

impl WriteBsonElement for () {
    fn write(&self, name: &str, out: &mut BytesMut) {
        out.put_i8(10);
        write_e_name(name, out);
    }
}

impl WriteBsonElement for i32 {
    fn write(&self, name: &str, out: &mut BytesMut) {
        out.put_i8(16);
        write_e_name(name, out);
        out.put_i32_le(*self);
    }
}

impl WriteBsonElement for i64 {
    fn write(&self, name: &str, out: &mut BytesMut) {
        out.put_i8(18);
        write_e_name(name, out);
        out.put_i64_le(*self);
    }
}
