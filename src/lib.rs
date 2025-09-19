pub fn rft() -> String {
    "Raft in rust".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = rft();
        assert_eq!(result, "Raft in rust");
    }
}
