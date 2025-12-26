use crate::Scalar;

pub const TOLERANCE: Scalar = 0.0000001;
pub const MAX_ITERATIONS: usize = 256;
pub const MAX_SUBINTERVALS: usize = 80;

pub fn find_smallest_root<F>(func: F, min: Scalar, max: Scalar) -> Result<Scalar, ()> 
where 
    F: Fn(Scalar) -> Scalar
{
    let mut subinterval_count: usize = 10;
    let mut interval_start = min;
    let mut interval_size = max - min;
    let mut iteration: usize = 0;
    while iteration < MAX_ITERATIONS {
        iteration += 1;

        let mut subinterval_values = vec![0.0; subinterval_count + 1];
        let mut function_values = vec![0.0; subinterval_count + 1];

        for i in 0..subinterval_count + 1 {
            subinterval_values[i] = interval_start + interval_size * (i as f64 / subinterval_count as f64);
            function_values[i] = func(subinterval_values[i]);

            if function_values[i].abs() < TOLERANCE {
                return Ok(subinterval_values[i]);
            }
        }

        for i in 0..subinterval_count + 1 {
            if function_values[i].is_sign_positive() != function_values[i].is_sign_positive() {
                // Interval passes over a root
                if (function_values[i] - function_values[i]).abs() < TOLERANCE {
                    return Ok(function_values[i]);
                }

                subinterval_count = 10;
                interval_start = subinterval_values[i];
                interval_size = interval_size / subinterval_count as f64;
                continue;
            }
        }

        // Couldn't find an interval where a root exists
        // This could mean we passed over a very small dip below or above f(x) == 0
        if subinterval_count > MAX_SUBINTERVALS {
            break;
        }
        subinterval_count *= 2;
    }

    return Err(());
}