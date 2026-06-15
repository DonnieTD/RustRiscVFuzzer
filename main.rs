use std::io;
use std::sync::Arc;
use std::path::Path;
use std::process::{Command,ExitStatus};
use std::sync::atomic::{AtomicUsize, Ordering};

// Constants

// Number of iterations to run before reporting statistics to the global statistics structure
const BATCH_SIZE = 1000;

// Stats Struct
struct Statistics {
    // Number of fuzz cases performed
    fuzz_cases: AtomicUsize,
}

// save input to disk with a unique filename based on thread id and run it through the fuzzed  program
fn fuzz<P: AsRef<Path>>(filename: P,input: &[u8]) -> io::Result<ExitStatus>{
    // Write out the input to a temp file
    std::fs::write(filename.as_ref(),input)?;

    // Run objdump against the file 
    let runner = Command::new("objdump").args(&[
        "-x",
        filename.as_ref().to_str().unwrap(),
    ]).output()?;

    Ok(runner.status)
}

fn worker(thread_id: usize, statistics: Arc<Statistics>) -> io::Result<()>{
    // Compute the filename
    let filename = format!("tmpinput{}",thread_id);
    
    // loop forever
    loop {
        fuzz(&filename, b"asdf")?;
        statistics
    }

    Ok(())
}

fn main() -> io::Result<()> {
    // List of all running threads 
    let mut threads = Vec::new();

    for thread_id in 0..4 {
        // Spawn the thread || move move's the thread id into the clojure of the worker
        threads.push(std::thread::spawn(move || worker(thread_id)));
    }
    
    // Waits for all threads to complete
    for th in threads {
        th.join().unwrap()?;
    }

    Ok(())
}
