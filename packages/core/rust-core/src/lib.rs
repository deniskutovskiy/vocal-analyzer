pub mod processor;
use processor::AudioProcessor;

#[no_mangle]
pub extern "C" fn calculate_rms(audio_buffer: *const f32, length: usize) -> f32 {
    if audio_buffer.is_null() || length == 0 {
        return 0.0;
    }
    let slice = unsafe { std::slice::from_raw_parts(audio_buffer, length) };
    let sum_of_squares: f32 = slice.iter().map(|&x| x * x).sum();
    (sum_of_squares / length as f32).sqrt()
}

#[no_mangle]
pub extern "C" fn calculate_spectral_centroid(
    audio_buffer: *const f32,
    length: usize,
    sample_rate: f32,
) -> f32 {
    if audio_buffer.is_null() || length == 0 {
        return 0.0;
    }
    let slice = unsafe { std::slice::from_raw_parts(audio_buffer, length) };
    let processor = AudioProcessor::new(sample_rate, length);
    processor.calculate_spectral_centroid(slice)
}

#[no_mangle]
pub extern "C" fn calculate_mfcc(
    audio_buffer: *const f32,
    length: usize,
    sample_rate: f32,
    num_coeffs: usize,
    out_ptr: *mut f32,
) {
    if audio_buffer.is_null() || length == 0 || out_ptr.is_null() {
        return;
    }
    let slice = unsafe { std::slice::from_raw_parts(audio_buffer, length) };
    let processor = AudioProcessor::new(sample_rate, length);
    let mfccs = processor.calculate_mfcc(slice, num_coeffs);

    unsafe {
        std::ptr::copy_nonoverlapping(mfccs.as_ptr(), out_ptr, num_coeffs);
    }
}

#[cfg(target_os = "android")]
#[allow(non_snake_case)]
pub mod android {
    use super::*;
    use jni::objects::{JClass, JFloatArray};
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
        unsafe {
            let array = JFloatArray::from_raw(audio_buffer);
            if env.get_float_array_region(&array, 0, &mut buf).is_err() {
                return 0.0;
            }
        }

        calculate_rms(buf.as_ptr(), length as usize)
    }

    #[no_mangle]
    pub extern "system" fn Java_expo_modules_vocalanalyzercore_VocalAnalyzerCoreModule_calculateSpectralCentroid(
        mut env: JNIEnv,
        _class: JClass,
        audio_buffer: jfloatArray,
        length: jint,
        sample_rate: jfloat,
    ) -> jfloat {
        if length == 0 || audio_buffer.is_null() {
            return 0.0;
        }

        let mut buf = vec![0.0f32; length as usize];
        unsafe {
            let array = JFloatArray::from_raw(audio_buffer);
            if env.get_float_array_region(&array, 0, &mut buf).is_err() {
                return 0.0;
            }
        }

        calculate_spectral_centroid(buf.as_ptr(), length as usize, sample_rate)
    }

    #[no_mangle]
    pub extern "system" fn Java_expo_modules_vocalanalyzercore_VocalAnalyzerCoreModule_calculateMfcc(
        mut env: JNIEnv,
        _class: JClass,
        audio_buffer: jfloatArray,
        length: jint,
        sample_rate: jfloat,
        num_coeffs: jint,
    ) -> jfloatArray {
        if length == 0 || audio_buffer.is_null() {
            return std::ptr::null_mut();
        }

        let mut buf = vec![0.0f32; length as usize];
        unsafe {
            let array = JFloatArray::from_raw(audio_buffer);
            if env.get_float_array_region(&array, 0, &mut buf).is_err() {
                return std::ptr::null_mut();
            }
        }

        let processor = AudioProcessor::new(sample_rate, length as usize);
        let mfccs = processor.calculate_mfcc(&buf, num_coeffs as usize);

        match env.new_float_array(num_coeffs) {
            Ok(output) => {
                env.set_float_array_region(&output, 0, &mfccs).unwrap();
                output.into_raw()
            }
            Err(_) => std::ptr::null_mut(),
        }
    }
}
