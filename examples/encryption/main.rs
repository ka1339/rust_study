use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};

fn sha256_hex(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn derive_key(password: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"rust_study/encryption:");
    hasher.update(password.as_bytes());
    hasher.finalize().into()
}

fn encrypt(password: &str, plaintext: &str) -> Result<String, String> {
    let key_bytes = derive_key(password);
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);

    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|error| format!("암호화 실패: {error}"))?;

    let mut encrypted = Vec::with_capacity(nonce_bytes.len() + ciphertext.len());
    encrypted.extend_from_slice(&nonce_bytes);
    encrypted.extend_from_slice(&ciphertext);

    Ok(STANDARD.encode(encrypted))
}

fn decrypt(password: &str, encrypted: &str) -> Result<String, String> {
    let encrypted = STANDARD
        .decode(encrypted)
        .map_err(|error| format!("Base64 디코딩 실패: {error}"))?;
    if encrypted.len() < 12 {
        return Err("잘못된 암호문 형식입니다".to_owned());
    }

    let (nonce_bytes, ciphertext) = encrypted.split_at(12);
    let key_bytes = derive_key(password);
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "복호화 실패: 비밀번호가 틀렸거나 데이터가 변조되었습니다".to_owned())?;

    String::from_utf8(plaintext).map_err(|error| format!("UTF-8 변환 실패: {error}"))
}

fn main() {
    let password = "공부용-비밀번호";
    let plaintext = "안녕하세요! AES-GCM 암호화 예제입니다.";

    println!("SHA-256: {}", sha256_hex("rust_study"));

    match encrypt(password, plaintext) {
        Ok(encrypted) => {
            println!("암호문: {encrypted}");
            match decrypt(password, &encrypted) {
                Ok(decrypted) => println!("복호화: {decrypted}"),
                Err(error) => println!("{error}"),
            }

            match decrypt("틀린-비밀번호", &encrypted) {
                Ok(_) => println!("예상과 다르게 복호화되었습니다"),
                Err(error) => println!("오류 검증: {error}"),
            }
        }
        Err(error) => println!("{error}"),
    }
}
