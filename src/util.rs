pub fn get_dir_name(hash: &str) -> String {
    hash[..2].to_owned()
}

pub fn get_file_name(hash: &str) -> String {
    hash[2..].to_owned()
}

pub fn verify_sha(sha: &str) -> bool {
    sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn get_header(buf: &[u8]) -> Option<&[u8]> {
    if buf.is_empty() {
        return None;
    }

    match buf.iter().position(|&b| b == 0) {
        Some(pos) => Some(&buf[..pos]),
        None => Some(buf),
    }
}

pub fn get_line_breakers(buf: &[u8]) -> Option<(&[u8], usize)> {
    if buf.is_empty() {
        return None;
    }

    match buf.iter().position(|&byte| byte == b'\n') {
        Some(pos) => Some((&buf[..pos], pos + 1)),
        None => Some((buf, buf.len())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gets_the_directory_name() {
        let sha = "50e2601cfc815d96c43f5c67a64f1ce4478eab4f";
        let dir_name = get_dir_name(sha);

        assert_eq!("50", dir_name);
    }

    #[test]
    fn gets_file_name() {
        let sha = "50e2601cfc815d96c43f5c67a64f1ce4478eab4f";
        let filename = get_file_name(sha);

        assert_eq!("e2601cfc815d96c43f5c67a64f1ce4478eab4f", filename);
    }

    #[test]
    fn verify_sha_value() {
        let sha = "50e2601cfc815d96c43f5c67a64f1ce4478eab4f";
        let valid_sha = verify_sha(sha);
        assert_eq!(valid_sha, true);
    }

    #[test]
    fn verify_get_header() {
        let sha = "50e2601cfc8\015d96c43f5c67a64f1ce447\08eab4f"
            .as_bytes()
            .to_vec();
        let first_null_char = get_header(&sha).unwrap();

        assert_eq!(first_null_char, "50e2601cfc8".as_bytes());
    }

    #[test]
    fn verify_spilt_at_new_line() {
        let buf = "50e2601cfc8\n15d96c43f5c67a64f1ce447\n8eab4f".as_bytes();
        let (file_name, index) = get_line_breakers(buf).unwrap();

        assert_eq!(file_name, "50e2601cfc8".as_bytes());
        assert_eq!(index, 11);
    }
}
