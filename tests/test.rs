use bind2::bind;

#[test]
fn test() {
    let (a, b) = (2, 3);
    bind!(a, &{b}, mut a, mut &b);
    let _ = (a, b);
    a = 2;
    b = &&3;
    let _ = (a, b);
}
