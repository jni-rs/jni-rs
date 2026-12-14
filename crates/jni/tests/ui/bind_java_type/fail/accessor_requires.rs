jni::bind_java_type! {
    MyClass => "com.example.MyClass",
    fields {
        value {
            sig = jint,
            #[jni(requires = "false")]
            get = value,
        },
    }
}

fn main() {}
