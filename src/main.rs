#![allow(
    non_snake_case,
    dead_code,
    unused_mut,
    unused_variables,
    unused_imports
)]
mod matrix;
use matrix::*;
use std::{
    env,
    error::Error,
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    range,
    time::{Duration, Instant},
};

fn REF64(matrix: &mut Matrix<f64>) {
    matrix.print((false, false));
    println!("+++++ REF +++++");
    let now = Instant::now();
    for n in 1..matrix.dim.1 {
        let ri_idx: usize = matrix.index(n, n);
        if matrix.data[ri_idx] == 0_f64 {
            continue;
        };
        for ri in n..matrix.dim.0 {
            let rj_idx: usize = matrix.index(ri + 1, n);
            let factor: f64 = -matrix.data[rj_idx] / matrix.data[ri_idx];
            matrix.ero3(n, ri + 1, factor);
            matrix.print((false, false));
            println!("=========");
        }
    }
    println!("+++++ FINISHED ({:?}) +++++", now.elapsed());
    matrix.print((false, false));
}
fn create_folders() -> Result<(), Box<dyn Error>> {
    // Can he build it?
    let mut BobTheBuilder = std::fs::DirBuilder::new();
    // Path buffer we build on.
    let path_buf = env::current_dir()?.join("LocalData");
    // Creates ../LocalData if it doesn't exist.
    if !&path_buf.exists() {
        BobTheBuilder.create(&path_buf)?;
    }
    // Creates ../LocalData/Exports if it doesn't exist.
    if let path_buf_mutated = &path_buf.join("Exports")
        && !path_buf_mutated.exists()
    {
        BobTheBuilder.create(path_buf_mutated)?;
    }
    // Yes he can!
    return Ok(());
}
fn create_csv(title: &str) -> Result<PathBuf, Box<dyn Error>> {
    // Can he build it?
    let mut BobTheBuilder = std::fs::DirBuilder::new();
    // Path buffer we build on.
    let mut path_buf = env::current_dir()?.join("LocalData/Exports").join(title);
    path_buf.add_extension("csv");
    // Creates ../LocalData/Exports/{title} if it doesn't exist.
    if !&path_buf.exists() {
        std::fs::File::create(&path_buf)?;
    }
    // Yes he can!
    return Ok(path_buf);
}
fn write_to_csv(csv: &PathBuf, record: &Vec<&str>) -> Result<(), Box<dyn Error>> {
    // So we can append.
    let file = OpenOptions::new().create(true).append(true).open(csv)?;
    // Creates Writer.
    let mut wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(file);
    // Appends.
    wtr.write_record(record)?;
    wtr.flush()?;
    return Ok(());
}
fn empty_csv(csv: &PathBuf) -> Result<(), Box<dyn Error>> {
    // If file doesn't exist, don't bother.
    if let Err(val) = std::fs::exists(csv) {
        return Ok(());
    } else if let Ok(val) = std::fs::exists(csv)
        && !val
    {
        return Ok(());
    };
    // Empties CSV.
    let mut file = OpenOptions::new().create(true).write(true).open(csv)?;
    file.set_len(0)?;
    file.flush()?;
    return Ok(());
}

fn produce<F: FnOnce(PathBuf)>(title: &str, closure: F) {
    let csv_res = create_csv(title);
    if csv_res.is_err() {
        return;
    }; // Make sure csv exists.
    let csv = csv_res.unwrap(); // Works with csv.

    if let Err(e) = empty_csv(&csv) {
        return;
    }; // Empties it if it exists.
    // Adds header to file.
    if write_to_csv(
        &csv,
        &vec![
            "A Dim",
            "B Dim",
            "Compute Time (Naive)",
            "Multi. Count (Naive)",
            "Compute Time (Strassen)",
            "Multi. Count (Strassen)",
            "Compute Ratio",
            "Multi. Count Ratio",
        ],
    )
    .is_err()
    {
        return;
    };
    // Runs the closure.
    closure(csv);
}

fn main() {
    let production_mode = true;
    //env::args().for_each(|arg| println!("{}", arg));
    //terminal::begin();

    // Make sure folder exists.
    if let Err(e) = create_folders() {
        return;
    }
    let rectangle_gen = |row_range: std::ops::Range<usize>, col_range: std::ops::Range<usize>, inner: usize| {
        return move |csv: PathBuf| {
            for row_dim in row_range {
                for col_dim in col_range.clone() {
                    // Creates random matrices.
                    let (mut b, mut c) = (
                        random_matrix::<f64>((row_dim, inner)),
                        random_matrix::<f64>((inner, col_dim)),
                    );
                    // Makes a record & declares relevant information.
                    let mut record: Vec<&str> = Vec::new();
                    let (mut now, mut _elapsed) = (Instant::now(), std::time::Duration::new(0, 0));

                    // Add dim info to record.
                    let (b_dim, c_dim) = (&b.dim_str(), &c.dim_str());
                    record.push(&b_dim);
                    record.push(&c_dim);

                    // Does Naive Multiplication.
                    let (computed_naive, multiplications1) = naive_method(&b, &c);
                    _elapsed = now.elapsed();

                    // Appends record with relevant info from Naive Multiplication.
                    let formatted_elapsed = format!("{:?}", _elapsed);
                    let formatted_multiplications = format!("{}", multiplications1);
                    record.push(&formatted_elapsed);
                    record.push(&formatted_multiplications);
                    let old_elapsed = _elapsed.clone();

                    // Does Strassen Multiplication.
                    now = Instant::now();
                    let (computed_strassen, multiplications2) = strassen_method_improv(&b, &c);
                    _elapsed = now.elapsed();

                    // Appends record with relevant info from Strassen Multiplication.
                    let formatted_elapsed = format!("{:?}", _elapsed);
                    let formatted_multiplications = format!("{}", multiplications2);
                    record.push(&formatted_elapsed);
                    record.push(&formatted_multiplications);

                    // Append Ratios of Compute & Multi Count.
                    let formatted_comp_ratio =
                        format!("{}", old_elapsed.as_secs_f64() / _elapsed.as_secs_f64());
                    let formatted_multi_ratio =
                        format!("{}", multiplications1 as f64 / multiplications2 as f64);
                    record.push(&formatted_comp_ratio);
                    record.push(&formatted_multi_ratio);
                    // Write record to csv.
                    if write_to_csv(&csv, &record).is_err() {
                        return;
                    }
                    println!("Finished writing data to CSV! data: {:?}", &record);
                }
            }
        };
    };
    let rectangle_avg_gen = |row_range: std::ops::Range<usize>, col_range: std::ops::Range<usize>| {
        return move |csv: PathBuf| {
            for row_dim in row_range {
                for col_dim in col_range.clone() {
                    // Creates estimate of average dim.
                    let dimmer = (row_dim + col_dim) / 2;
                    // Creates random matrices.
                    let (mut b, mut c) = (
                        random_matrix::<f64>((row_dim, dimmer)),
                        random_matrix::<f64>((dimmer, col_dim)),
                    );
                    // Makes a record & declares relevant information.
                    let mut record: Vec<&str> = Vec::new();
                    let (mut now, mut _elapsed) = (Instant::now(), std::time::Duration::new(0, 0));

                    // Add dim info to record.
                    let (b_dim, c_dim) = (&b.dim_str(), &c.dim_str());
                    record.push(&b_dim);
                    record.push(&c_dim);

                    // Does Naive Multiplication.
                    let (computed_naive, multiplications1) = naive_method(&b, &c);
                    _elapsed = now.elapsed();

                    // Appends record with relevant info from Naive Multiplication.
                    let formatted_elapsed = format!("{:?}", _elapsed);
                    let formatted_multiplications = format!("{}", multiplications1);
                    record.push(&formatted_elapsed);
                    record.push(&formatted_multiplications);
                    let old_elapsed = _elapsed.clone();

                    // Does Strassen Multiplication.
                    now = Instant::now();
                    let (computed_strassen, multiplications2) = strassen_method_improv(&b, &c);
                    _elapsed = now.elapsed();

                    // Appends record with relevant info from Strassen Multiplication.
                    let formatted_elapsed = format!("{:?}", _elapsed);
                    let formatted_multiplications = format!("{}", multiplications2);
                    record.push(&formatted_elapsed);
                    record.push(&formatted_multiplications);

                    // Append Ratios of Compute & Multi Count.
                    let formatted_comp_ratio =
                        format!("{}", old_elapsed.as_secs_f64() / _elapsed.as_secs_f64());
                    let formatted_multi_ratio =
                        format!("{}", multiplications1 as f64 / multiplications2 as f64);
                    record.push(&formatted_comp_ratio);
                    record.push(&formatted_multi_ratio);
                    // Write record to csv.
                    if write_to_csv(&csv, &record).is_err() {
                        return;
                    }
                    println!("Finished writing data to CSV! data: {:?}", &record);
                }
            }
        };
    };
    let square_aggregate_gen = |range: std::ops::Range<usize>, sample_count: usize| {
        return move |csv: PathBuf| {
            for square_dim in range {
                // Makes a record & declares relevant information.
                let mut record: Vec<&str> = Vec::new();
                // Add dim info to record.
                let dim = format!("({},{})", square_dim, square_dim);
                record.push(&dim);
                record.push(&dim);
                let mut elapsed1: f64 = 0_f64;
                let mut elapsed2: f64 = 0_f64;
                let mut multiplications1: usize = 0;
                let mut multiplications2: usize = 0;
                for i in 0..sample_count {
                    // Creates random matrices.
                    let (mut b, mut c) = (
                        random_matrix::<f64>((square_dim, square_dim)),
                        random_matrix::<f64>((square_dim, square_dim)),
                    );

                    let (mut now, mut _elapsed) = (Instant::now(), std::time::Duration::new(0, 0));

                    // Does Naive Multiplication.
                    let (computed_naive, _multiplications1) = naive_method(&b, &c);
                    elapsed1 += now.elapsed().as_secs_f64();
                    multiplications1 = _multiplications1;
                    // Does Strassen Multiplication.
                    now = Instant::now();
                    let (computed_strassen, _multiplications2) = strassen_method_improv(&b, &c);
                    elapsed2 += now.elapsed().as_secs_f64();
                    multiplications2 = _multiplications2;
                }
                elapsed1 /= sample_count as f64;
                elapsed2 /= sample_count as f64;
                // Appends record with relevant info from Naive Multiplication.
                let formatted_elapsed = format!("{:?}", elapsed1);
                let formatted_multiplications = format!("{}", multiplications1);
                record.push(&formatted_elapsed);
                record.push(&formatted_multiplications);

                // Appends record with relevant info from Strassen Multiplication.
                let formatted_elapsed = format!("{:?}", elapsed2);
                let formatted_multiplications = format!("{}", multiplications2);
                record.push(&formatted_elapsed);
                record.push(&formatted_multiplications);

                // Append Ratios of Compute & Multi Count.
                let formatted_comp_ratio = format!("{}", elapsed1 / elapsed2);
                let formatted_multi_ratio =
                    format!("{}", multiplications1 as f64 / multiplications2 as f64);
                record.push(&formatted_comp_ratio);
                record.push(&formatted_multi_ratio);
                // Write record to csv.
                if write_to_csv(&csv, &record).is_err() {
                    return;
                }
                println!("Finished writing data to CSV! data: {:?}", &record);
            }
        };
    };
    let square_gen = |range: std::ops::Range<usize>| {
        return move |csv: PathBuf| {
            for square_dim in range {
                // Creates random matrices.
                let (mut b, mut c) = (
                    random_matrix::<f64>((square_dim, square_dim)),
                    random_matrix::<f64>((square_dim, square_dim)),
                );

                // Makes a record & declares relevant information.
                let mut record: Vec<&str> = Vec::new();
                let (mut now, mut _elapsed) = (Instant::now(), std::time::Duration::new(0, 0));

                // Add dim info to record.
                let (b_dim, c_dim) = (&b.dim_str(), &c.dim_str());
                record.push(&b_dim);
                record.push(&c_dim);

                // Does Naive Multiplication.
                let (computed_naive, multiplications1) = naive_method(&b, &c);
                _elapsed = now.elapsed();

                // Appends record with relevant info from Naive Multiplication.
                let formatted_elapsed = format!("{:?}", _elapsed);
                let formatted_multiplications = format!("{}", multiplications1);
                record.push(&formatted_elapsed);
                record.push(&formatted_multiplications);
                let old_elapsed = _elapsed.clone();

                // Does Strassen Multiplication.
                now = Instant::now();
                let (computed_strassen, multiplications2) = strassen_method_improv(&b, &c);
                _elapsed = now.elapsed();

                // Appends record with relevant info from Strassen Multiplication.
                let formatted_elapsed = format!("{:?}", _elapsed);
                let formatted_multiplications = format!("{}", multiplications2);
                record.push(&formatted_elapsed);
                record.push(&formatted_multiplications);

                // Append Ratios of Compute & Multi Count.
                let formatted_comp_ratio =
                    format!("{}", old_elapsed.as_secs_f64() / _elapsed.as_secs_f64());
                let formatted_multi_ratio =
                    format!("{}", multiplications1 as f64 / multiplications2 as f64);
                record.push(&formatted_comp_ratio);
                record.push(&formatted_multi_ratio);
                // Write record to csv.
                if write_to_csv(&csv, &record).is_err() {
                    return;
                }
                println!("Finished writing data to CSV! data: {:?}", &record);
            }
        };
    };
    if production_mode {
        // Creates the rectangle average inner csv.
        produce("method_diff_square_aggregate", square_aggregate_gen(30..531 as usize,3));
        return;
    }
    /*
        let (mut b, mut c) = (
        random_matrix::<f64>((1000, 1000)),
        random_matrix::<f64>((1000, 1000)),
    );
    println!("A(size: {}, dim: {})", b.size_str(), b.dim_str());
    println!("x");
    println!("B(size: {}, dim: {})", c.size_str(), c.dim_str());
    println!("=");
    println!("+++++ NAIVE MATR MULTI +++++");
    let (mut now, mut _elapsed) = (Instant::now(), std::time::Duration::new(0, 0));
    let (computed_naive, multiplications1) = naive_method(&b, &c);
    _elapsed = now.elapsed();
    //match computed_naive {
    //    Ok(matr) => matr.print((false,false)),
    //    Err(res) => println!("{}", res),
    //};
    println!(
        "+++++ FINISHED ({:?}, {} multiplications) +++++",
        _elapsed, multiplications1
    );
    println!("+++++ STRASSEN MATR MULTI +++++");
    now = Instant::now();
    let (computed_strassen, multiplications2) = strassen_method(&b, &c);
    _elapsed = now.elapsed();
    //match computed_strassen {
    //    Ok(matr) => matr.print((false,false)),
    //    Err(res) => println!("{}", res),
    //};
    println!(
        "+++++ FINISHED ({:?}, {} multiplications) +++++",
        _elapsed, multiplications2
    );
    println!("===== MATRIX USED MEMORY =====");
    println!("{}", b.size_str());
    println!("{}", c.size_str());
    println!("{}", &computed_strassen.unwrap().size_str());
     */
}
