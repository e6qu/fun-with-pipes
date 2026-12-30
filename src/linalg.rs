//! Conjugate gradients on dense F64 matrices for the interpreter. The C runtime
//! (runtime/fwp_rt_prims.c) does the same operations in the same order, so
//! results agree bit for bit. Factorizations are in lib/linear.fwp.

/// Conjugate gradient for symmetric positive-definite a.
pub fn cg(max_iter: i64, tol: f64, n: usize, a: &[f64], b: &[f64]) -> Vec<f64> {
    let dot = |x: &[f64], y: &[f64]| {
        let mut s = 0.0;
        for i in 0..n {
            s += x[i] * y[i];
        }
        s
    };
    let mut x = vec![0.0; n];
    let mut r = b.to_vec();
    let mut p = r.clone();
    let mut rs = dot(&r, &r);
    let mut ap = vec![0.0; n];
    for _ in 0..max_iter.max(0) {
        if rs.sqrt() <= tol {
            break;
        }
        for i in 0..n {
            let mut s = 0.0;
            for j in 0..n {
                s += a[i * n + j] * p[j];
            }
            ap[i] = s;
        }
        let alpha = rs / dot(&p, &ap);
        for i in 0..n {
            x[i] += alpha * p[i];
            r[i] -= alpha * ap[i];
        }
        let rs_new = dot(&r, &r);
        let beta = rs_new / rs;
        for i in 0..n {
            p[i] = r[i] + beta * p[i];
        }
        rs = rs_new;
    }
    x
}
