#![allow(non_snake_case, unused_mut, unused_variables)]
mod matrix;
use matrix::*;
use std::{
    error::Error,
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    time::{Duration, Instant},
};
fn working_dir() -> Result<PathBuf, Box<dyn Error>> {
    let path_buf = std::env::current_exe()?.parent().unwrap().to_path_buf(); // Use this for building.
    // let path_buf = std::env::current_dir()?; // Use this for debugging.
    return Ok(path_buf);
}
// Creates support folders if they do not exist.
fn create_folders() -> Result<(), Box<dyn Error>> {
    // Can he build it?
    let mut BobTheBuilder = std::fs::DirBuilder::new();
    // Path buffer we build on.
    // Fix this

    let path_buf = working_dir()?.join("LocalData"); // Use this for building.
    // let path_buf = std::env::current_dir()?.join("LocalData"); // Use this for debugging.
    println!(
        "CREATING FOLDERS IN {:?}!\n IF YOU DONT WANT TO WRITE HERE, ABANDON PROGRAM NOW!",
        &path_buf
    );
    std::thread::sleep(Duration::from_millis(5000));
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
// Creates a .csv if it doesn't exist.
fn create_csv(title: &str) -> Result<PathBuf, Box<dyn Error>> {
    // Can he build it?
    let mut BobTheBuilder = std::fs::DirBuilder::new();
    // Path buffer we build on.
    let mut path_buf = working_dir()?.join("LocalData/Exports").join(title);
    path_buf.add_extension("csv");
    // Creates ../LocalData/Exports/{title} if it doesn't exist.
    if !&path_buf.exists() {
        std::fs::File::create(&path_buf)?;
    }
    // Yes he can!
    return Ok(path_buf);
}
// Writes a record to a .csv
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
// Empties a .csv file if it exists.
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
// Produces .csv files used for graphing of data given a title, header data, and a closure to run.
fn produce<F: FnOnce(PathBuf)>(title: &str, header_data: &Vec<&str>, closure: F) {
    let csv_res = create_csv(title);
    if csv_res.is_err() {
        return;
    }; // Make sure csv exists.
    let csv = csv_res.unwrap(); // Works with csv.

    if let Err(e) = empty_csv(&csv) {
        return;
    }; // Empties it if it exists.
    // Adds header to file.
    if write_to_csv(&csv, header_data).is_err() {
        return;
    };
    // Runs the closure.
    closure(csv);
}

fn main() {
    let production_mode = true;
    // Make sure folder exists.
    if let Err(e) = create_folders() {
        return;
    }
    /*
    Macro for creating closure to use produce on that creates a .csv with records
    of naive vs strassen on arbitrarily sized inner dimensions and variale sized
    outer dimensions.
    */
    let rectangle_gen = |row_range: std::ops::Range<usize>,
                         col_range: std::ops::Range<usize>,
                         inner: usize| {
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
                    let (computed_strassen, multiplications2) = strassen_method(&b, &c);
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
    /*
    Macro for creating closure to use produce on that creates a .csv with records
    of naive vs strassen on variale sized outer dimensions. Inner dimension is
    average of outer dimensions.
    */
    let rectangle_avg_gen = |row_range: std::ops::Range<usize>,
                             col_range: std::ops::Range<usize>| {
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
                    let (computed_strassen, multiplications2) = strassen_method(&b, &c);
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
    /*
    Macro for creating closure to use produce on that creates a .csv with records
    of naive vs strassen on variable square matrices, aggregating the runtimes
    to create "smoother" data.
    */
    let square_aggregate_gen = |range: std::ops::Range<usize>, sample_count: usize| {
        return move |csv: PathBuf| {
            for square_dim in range {
                // Makes a record & declares relevant information.
                let mut record: Vec<&str> = Vec::new();
                // Add dim info to record.
                let dim = format!("({}x{})", square_dim, square_dim);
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
                    let (computed_strassen, _multiplications2) = strassen_method(&b, &c);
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
    /*
    Macro for creating closure to use produce on that creates a .csv with records
    of naive vs strassen on variable square matrices.
    */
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
                let (computed_strassen, multiplications2) = strassen_method(&b, &c);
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
    /*
    Macro for creating closure to use produce on that creates a .csv with records
    of the Normwise Relative Error of Sensitivity of naive vs strassen for variable square matrices.
    */
    let sensitivity_gen = |range: std::ops::Range<usize>| {
        return move |csv: PathBuf| {
            // Anon func to find abs difference. Should be as close to zero as possible.
            let err = |matr32: &Matrix<f32>, matr64: &Matrix<f64>| -> f64 {
                let mut diff = 0.0_f64;
                let mut denom = 0.0_f64;
                for i in 0..matr32.dim.0 * matr32.dim.1 {
                    let d = matr32.data[i] as f64 - matr64.data[i];
                    diff += d * d;
                    denom += matr64.data[i] * matr64.data[i];
                }
                (diff / denom).sqrt() // Normwise relative error
            };

            for square_dim in range {
                // Makes a record & declares relevant information.
                let mut record: Vec<&str> = Vec::new();
                // Add dim info to record.
                let dim = format!("({}x{})", square_dim, square_dim);
                record.push(&dim);
                record.push(&dim);

                // Creates random matrices.
                let (mut b32, mut c32) = (
                    random_matrix_float_medium::<f32>((square_dim, square_dim)),
                    random_matrix_float_medium::<f32>((square_dim, square_dim)),
                );
                let (mut b64, mut c64) = (
                    Matrix::new(
                        (square_dim, square_dim),
                        Some(
                            b32.data
                                .clone()
                                .into_iter()
                                .map(|x| x as f64)
                                .collect::<Vec<f64>>(),
                        ),
                    ),
                    Matrix::new(
                        (square_dim, square_dim),
                        Some(
                            c32.data
                                .clone()
                                .into_iter()
                                .map(|x| x as f64)
                                .collect::<Vec<f64>>(),
                        ),
                    ),
                );

                // Does Naive Multiplication.
                let (computed_naive32, _multiplications1) = naive_method32(&b32, &c32);
                let (computed_naive64, _multiplications1) = naive_method(&b64, &c64);
                // Does Strassen Multiplication.
                let (computed_strassen32, _multiplications2) = strassen_method32(&b32, &c32);

                // Finds Error.
                let baseline_64 = computed_naive64.unwrap();
                let strassen_err = err(&computed_strassen32.unwrap(), &baseline_64);
                let naive_err = err(&computed_naive32.unwrap(), &baseline_64);

                // Turns Normwise Relative Error Data into Strings.
                let strassen_err_str = format!("{}", strassen_err);
                let naive_err_str = format!("{}", naive_err);
                let total_err_str = format!("{}", strassen_err - naive_err);
                let ratio_err_str = format!("{}", strassen_err / naive_err);

                // Pushes Normwise Relative Error Data to Record.
                record.push(&naive_err_str);
                record.push(&strassen_err_str);
                record.push(&total_err_str);
                record.push(&ratio_err_str);

                // Write record to csv.
                if write_to_csv(&csv, &record).is_err() {
                    return;
                }
                println!("Finished writing data to CSV! data: {:?}", &record);
            }
        };
    };
    // Set production mode to true for builds of this project.
    if production_mode {
        /*
         * Method_diff_rectangle_avginner.csv producer.
         * (30-200xAVG)x(AVGx30-200).
         */
        produce(
            "method_diff_rectangle_avginner",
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
            rectangle_avg_gen(30..201 as usize, 30..201 as usize),
        );
        /*
         * Method_diff_rectangle_48inner.csv producer.
         * (30-200x48)x(48x30-200).
         */
        produce(
            "method_diff_rectangle_48inner",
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
            rectangle_gen(30..201 as usize, 30..201 as usize, 48 as usize),
        );
        /*
         * Method_diff_rectangle_64inner.csv producer.
         * (30-200x64)x(64x30-200).
         */
        produce(
            "method_diff_rectangle_64inner",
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
            rectangle_gen(30..201 as usize, 30..201 as usize, 64 as usize),
        );
        /*
         * Method_diff_rectangle_96inner.csv producer.
         * (30-200x96)x(96x30-200).
         */
        produce(
            "method_diff_rectangle_96inner",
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
            rectangle_gen(30..201 as usize, 30..201 as usize, 96 as usize),
        );
        /*
         * Method_diff_rectangle_128inner.csv producer.
         * (30-200x128)x(128x30-200).
         */
        produce(
            "method_diff_rectangle_128inner",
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
            rectangle_gen(30..201 as usize, 30..201 as usize, 128 as usize),
        );
        /*
         * Method_diff_square_aggregate.csv producer.
         * (30-530x30-530)x(30-530x30-530).
         * Aggregates with a sample count of 3.
         */
        produce(
            "method_diff_square_aggregate",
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
            square_aggregate_gen(30..531 as usize, 3),
        );
        /*
         * Method_diff_sensitivity.csv producer.
         * (30-230x30-230)x(30-230x30-230).
         */
        produce(
            "method_diff_sensitivity",
            &vec![
                "A Dim",
                "B Dim",
                "Normwise Relative Error (Naive)",
                "Normwise Relative Error (Strassen)",
                "Difference of Normwise Relative Error (Strassen - Naive)",
                "Ratio of Normwise Relative Error (Strassen / Naive)",
            ],
            sensitivity_gen(30..231 as usize),
        );
        return;
    }
}
/*
For most the following vector reference is great:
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
However for sensitivity testing:
    &vec![
            "A Dim",
            "B Dim",
            "Absolute Difference (Naive)",
            "Absolute Difference (Strassen)",
            "Difference of Absolute Differences (Strassen - Naive)",
            "Ratio of Absolute Differences (Strassen / Naive)",
        ],
*/
