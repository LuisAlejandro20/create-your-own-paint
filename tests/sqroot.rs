use byop::vec2::Vec2;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_sq() {
        let vec = Vec2 {x: 3.0, y: 4.0};
        assert_eq!(Vec2::length(vec), 5.0);
    }
}