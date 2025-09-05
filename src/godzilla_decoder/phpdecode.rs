use crate::enums::{DecodeErrorType, PhpEncoderType};
use base64::{Engine as _, engine::general_purpose};
use encoding_rs::{GBK, UTF_8};
use flate2::read::GzDecoder;
use std::io::Read;
use url::form_urlencoded;

pub fn php_response_decode(
    encoder_type: &PhpEncoderType,
    data: &str,
    password: &str,
    key: &str,
) -> Result<String, DecodeErrorType> {
    if data.is_empty() || password.is_empty() || key.is_empty() {
        return Err(DecodeErrorType::EmptyInput);
    }
    match encoder_type {
        PhpEncoderType::PhpXorRaw => {
            if data.len() < 32 {
                Err(DecodeErrorType::NotEnoughLength)
            } else {
                let new_array = &data.as_bytes()[16..data.len() - 16];
                let new_array_str = match std::str::from_utf8(new_array) {
                    Ok(s) => s,
                    Err(_) => return Err(DecodeErrorType::CantDecodeErrFromUtf8),
                };
                let xored_data = match functions::xor_tools(new_array_str, key) {
                    Ok(bytes) => bytes,
                    Err(_) => return Err(DecodeErrorType::CantDecodeErrFromUtf8),
                };
                let decoded_data = match functions::gzip_decode(&xored_data) {
                    Ok(bytes) => bytes,
                    Err(_) => return Err(DecodeErrorType::Base64DecodeErr),
                };
                let (response_result, _, _) = GBK.decode(&decoded_data);
                let response_result = response_result.into_owned();
                Ok(response_result)
            }
        }
        PhpEncoderType::PhpXorBase64 => {
            if data.len() < 32 {
                Err(DecodeErrorType::NotEnoughLength)
            } else {
                let new_array = &data.as_bytes()[16..data.len() - 16];
                let new_array_str = match std::str::from_utf8(new_array) {
                    Ok(s) => s,
                    Err(_) => return Err(DecodeErrorType::CantDecodeErrFromUtf8),
                };
                let xored_data = match functions::xor_tools(new_array_str, key) {
                    Ok(bytes) => bytes,
                    Err(_) => return Err(DecodeErrorType::CantDecodeErrFromUtf8),
                };
                let decoded_data = match functions::gzip_decode(&xored_data) {
                    Ok(bytes) => bytes,
                    Err(_) => return Err(DecodeErrorType::Base64DecodeErr),
                };
                let (response_result, _, had_errors) = UTF_8.decode(&decoded_data);
                let response_result = if had_errors {
                    // 如果 UTF-8 解码失败，尝试使用 GBK 编码
                    let (gbk_result, _, _) = GBK.decode(&decoded_data);
                    gbk_result.into_owned()
                } else {
                    // UTF-8 解码成功，直接使用结果
                    response_result.into_owned()
                };
                Ok(response_result)
            }
        }
        PhpEncoderType::PhpEvalXorBase64 => Ok("还没实现".to_string()),
    }
}

pub fn php_request_decode(
    encoder_type: &PhpEncoderType,
    data: &str,
    password: &str,
    key: &str,
) -> Result<String, DecodeErrorType> {
    if data.is_empty() || password.is_empty() || key.is_empty() {
        return Err(DecodeErrorType::EmptyInput);
    }
    match encoder_type {
        PhpEncoderType::PhpXorRaw => {
            if data.len() < 32 {
                Err(DecodeErrorType::NotEnoughLength)
            } else {
                let new_array = &data.as_bytes()[16..data.len() - 16];
                let new_array_str = match std::str::from_utf8(new_array) {
                    Ok(s) => s,
                    Err(_) => return Err(DecodeErrorType::CantDecodeErrFromUtf8),
                };
                let xored_data = match functions::xor_tools(new_array_str, key) {
                    Ok(bytes) => bytes,
                    Err(_) => return Err(DecodeErrorType::CantDecodeErrFromUtf8),
                };
                let decoded_data = match functions::gzip_decode(&xored_data) {
                    Ok(bytes) => bytes,
                    Err(_) => return Err(DecodeErrorType::Base64DecodeErr),
                };
                let (response_result, _, _) = GBK.decode(&decoded_data);
                let response_result = response_result.into_owned();
                Ok(response_result)
            }
        }
        PhpEncoderType::PhpXorBase64 => {
            let decoded_pairs: Vec<(String, String)> = form_urlencoded::parse(data.as_bytes())
                .into_owned()
                .collect();

            let decoded_query = decoded_pairs
                .iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<String>>()
                .join("&");
            let parts: Vec<&str> = decoded_query.split('&').collect();

            if parts.len() >= 2 {
                let second_part = &parts[1];
                let parts: Vec<&str> = second_part.split('=').collect();
                if parts.len() >= 2 {
                    let second_part = &parts[1];
                    match functions::xor_tools(second_part, key) {
                        Ok(xor_result_bytes) => {
                            // Step 1: Decode Gzip after XOR
                            match functions::gzip_decode(&xor_result_bytes) {
                                Ok(decompressed_bytes) => {
                                    // Step 2: Decode UTF-8 after Gzip
                                    let (response_result, _, had_errors) =
                                        UTF_8.decode(&decompressed_bytes);
                                    if had_errors {
                                        // Fallback to GBK if UTF-8 fails
                                        let (gbk_result, _, _) = GBK.decode(&decompressed_bytes);
                                        Ok::<String, _>(gbk_result.into_owned())
                                    } else {
                                        Ok(response_result.into_owned())
                                    }
                                }
                                Err(_) => match functions::xor_tools(second_part, key) {
                                    Ok(result) => {
                                        let (response_result, _, _) = UTF_8.decode(&result);
                                        let response_result = response_result.into_owned();
                                        Ok(response_result)
                                    }
                                    Err(_) => Err(DecodeErrorType::XorErr),
                                },
                            }
                        }
                        _ => Err(DecodeErrorType::XorErr)?,
                    }
                } else {
                    Err(DecodeErrorType::NotEnoughLength)
                }
            } else {
                Err(DecodeErrorType::NotEnoughLength)
            }
        }
        PhpEncoderType::PhpEvalXorBase64 => Ok("还没实现".to_string()),
    }
}
mod functions {
    use super::*;
    /// Decodes a Base64-encoded string, returning a byte vector.
    pub fn base64_decode(data: &str) -> Result<Vec<u8>, base64::DecodeError> {
        general_purpose::STANDARD.decode(data)
    }

    /// Decompresses Gzip-compressed bytes, returning the decompressed byte vector.
    pub fn gzip_decode(data: &[u8]) -> Result<Vec<u8>, std::io::Error> {
        let mut decoder = GzDecoder::new(data);
        let mut decoded_data = Vec::new();
        decoder.read_to_end(&mut decoded_data)?;
        Ok(decoded_data)
    }
    /// Performs a XOR operation on the data.
    pub fn xor_tools(data: &str, key: &str) -> Result<Vec<u8>, DecodeErrorType> {
        let mut cs = match functions::base64_decode(data) {
            Ok(bytes) => bytes,
            Err(_) => return Err(DecodeErrorType::XorErr),
        };
        let len = cs.len();
        let key_bytes = key.as_bytes();
        for i in 0..len {
            cs[i] = cs[i] ^ key_bytes[(i + 1) & 15];
        }
        Ok(cs)
    }
}
