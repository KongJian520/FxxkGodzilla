use thiserror::Error;

#[derive(Default, Debug, PartialEq)]
pub enum PayloadType {
    #[default]
    PHP,
    ASP,
    CSharp,
    Java,
}

#[derive(Default, Debug, PartialEq)]
pub enum PhpEncoderType {
    #[default]
    PhpEvalXorBase64,
    PhpXorRaw,
    PhpXorBase64,
}

#[derive(Default, Debug, PartialEq)]
pub enum AspEncoderType {
    #[default]
    AspEvalXorBase64,
    AspEvalBase64,
    AspBase64,
    AspXorRaw,
}

#[derive(Default, Debug, PartialEq)]
pub enum CSharpEncoderType {
    #[default]
    CsharpAsmxAesBase64,
    CSharpEvalAesBase64,
    CSharpAesBase64,
    CSharpAesRaw,
}

#[derive(Default, Debug, PartialEq)]
pub enum JavaEncoderType {
    #[default]
    JavaAesBase64,
    JavaAesRaw,
}

/// 统一的错误类型枚举，包含所有可能的解码失败原因。
#[derive(Debug)]
pub enum DecodeErrorType {
    Ok,
    EmptyInput,
    NotEnoughLength,
    CantDecodeErrFromUtf8,
    Base64DecodeErr,
    XorErr,
    GZipDecodeErr,
}
