#[no_mangle]
pub extern "C" fn calculate_rms(audio_buffer: *const f32, length: usize) -> f32 {
    if audio_buffer.is_null() || length == 0 {
        return 0.0;
    }
    let slice = unsafe { std::slice::from_raw_parts(audio_buffer, length) };
    let sum_of_squares: f32 = slice.iter().map(|&x| x * x).sum();
    (sum_of_squares / length as f32).sqrt()
}

#[cfg(target_os = "android")]
#[allow(non_snake_case)]
pub mod android {
    use super::*;
    use jni::objects::JClass;
    use jni::sys::{jfloat, jfloatArray, jint};
    use jni::JNIEnv;

    #[no_mangle]
    pub extern "system" fn Java_expo_modules_vocalanalyzercore_VocalAnalyzerCoreModule_calculateRms(
        mut env: JNIEnv,
        _class: JClass,
        audio_buffer: jfloatArray,
        length: jint,
    ) -> jfloat {
        if length == 0 || audio_buffer.is_null() {
            return 0.0;
        }

        let mut buf = vec![0.0f32; length as usize];
        if env
            .get_float_array_region(audio_buffer, 0, &mut buf)
            .is_err()
        {
            return 0.0;
        }

        calculate_rms(buf.as_ptr(), length as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
