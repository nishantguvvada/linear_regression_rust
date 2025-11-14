fn main() {
    let x = vec![4.0, 6.0];
    let y = vec![200.0, 350.0];
    let alpha = 0.01;

    // find the value of w and b such that the equation y = wx + b models the data
    let mut w = 0.0;
    let mut b = 0.0;
    let m = x.len();
    println!("Total number of observations: {}", m);

    // L = Summation of (y - (wx + b)) ** 2 / m
    // w = w - alpha x dL/dw
    // b = b - alpha x dL/db
    // find the value of dL/dw and dL/db

    fn calculate_derivative(w: f64, b: f64, x: &Vec<f64>, y: &Vec<f64>, m: usize) -> (f64, f64) {
        let mut dw = 0.0;
        let mut db = 0.0;
        let m_f64 = m as f64;
        let mut error_value = 0.0;

        for i in 0..m {
            let error = (w * x[i] + b) - y[i];
            error_value += error;
            let idw = error * x[i] / m_f64;
            let idb = error / m_f64;
            dw += idw;
            db += idb;
        }

        println!("dw: {dw:?}, db: {db:?}");
        println!("Error: {error_value:?}");

        return (dw, db);
    }

    for _i in 0..20 {
        let (d_l_dw, d_l_db) = calculate_derivative(w, b, &x, &y, m);

        w = w - alpha * d_l_dw;
        b = b - alpha * d_l_db;
        println!("w and b : {w:?} and {b:?}")
    }

    println!("Optimized-final w and b : {w:?} and {b:?}");

    println!("x: {x:?}");
    println!("y: {y:?}");
}

// fn multiply_vec_by_scalar<T>(vector: Vec<T>, scalar: T) -> Vec<T>
// where
//     T: std::ops::Mul<Output = T> + Copy,
// {
//     vector.into_iter().map(|x| x * scalar).collect()
// }

// fn divide_vec_by_scalar<T>(vector: Vec<T>, scalar: T) -> Vec<T>
// where
//     T: std::ops::Div<Output = T> + Copy,
// {
//     vector.into_iter().map(|x| x / scalar).collect()
// }
