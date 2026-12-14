#![cfg(feature = "invocation")]

use jni::{
    jni_sig, jni_str,
    objects::{JMap, JObject, JString},
};

mod util;
use util::{attach_current_thread, unwrap};

#[test]
pub fn jmap_push_and_iterate() {
    attach_current_thread(|env| {
        let data = &[
            jni_str!("hello"),
            jni_str!("world"),
            jni_str!("from"),
            jni_str!("test"),
        ];

        // Create a new map. Use LinkedHashMap to have predictable iteration order
        let map_object = unwrap(
            env.new_object(jni_str!("java/util/LinkedHashMap"), jni_sig!("()V"), &[]),
            env,
        );
        let map = unwrap(JMap::cast_local(env, map_object), env);

        // Push all strings
        unwrap(
            data.iter().try_for_each(|s| {
                JString::from_jni_str(env, s)
                    .map(JObject::from)
                    .and_then(|s| map.put(env, &s, &s).map(|_| ()))
            }),
            env,
        );

        // Collect the keys using the JMap iterator
        let mut collected = Vec::new();
        unwrap(
            map.iter(env).and_then(|mut iter| {
                while let Some(e) = iter.next(env)? {
                    let value = e.value(env)?;
                    let s = env.cast_local::<JString>(value)?;
                    let s = s.mutf8_chars(env)?;

                    collected.push(s.to_owned());
                }
                Ok(())
            }),
            env,
        );

        let orig = data.to_vec();
        assert_eq!(orig, collected);
        Ok(())
    })
    .unwrap();
}

#[test]
fn map_defaults_on_java_8_or_newer() {
    attach_current_thread(|env| {
        let obj = env.new_object(jni_str!("java/util/HashMap"), jni_sig!("()V"), &[])?;
        let map = JMap::cast_local(env, obj)?;
        let key = env.new_string("key")?;
        let fallback = env.new_string("fallback")?;
        let value = map.get_or_default(env, &key, &fallback)?;
        assert!(env.is_same_object(value, &fallback)?);
        map.put(env, &key, &JObject::null())?;
        assert!(map.get_or_default(env, &key, &fallback)?.is_null());
        Ok(())
    })
    .unwrap();
}
