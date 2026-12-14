// Test that fn/raw cannot be used with regular methods

use jni::EnvUnowned;
use jni::bind_java_type;
use jni::sys::jint;

extern "system" fn raw_method<'local>(_env: EnvUnowned<'local>, _this: jni::objects::JObject<'local>) -> jint {
    42
}

bind_java_type! {
    rust_type = TestClass,
    java_type = "com.example.TestClass",
    methods = {
        fn test_method {
            sig = () -> jint,
            fn = raw_method,
            raw = true,
        }
    }
}

fn main() {}
