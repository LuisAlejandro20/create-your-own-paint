#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn prueba_raiz(vec: Vec2) -> f32 {
        let vec = Vec2 { x: 3.0, y: 4.0};
        assert_eq!(Vec2::length(vec), 5);
    }
}