fn compose(f: impl Fn(f64) -> f64, g: impl Fn(f64) -> f64) -> impl Fn(f64) -> f64 {
    move |x| g(f(x))
}

fn main() {
    let f = |x| x + 1.0;
    let g = |x| x * x;
    println!("{} {}", compose(f, g)(3.0), compose(g, f)(3.0));
}
