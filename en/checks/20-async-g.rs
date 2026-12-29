// section 6: ten thousand threads, and the same ten thousand tables with Tokio (with cargo, in .ordenes)
#![allow(unexpected_cfgs)]

use std::time::{Duration, Instant};

#[cfg(not(feature = "tokio"))]
fn main() {
    let clock = Instant::now();
    let mut tables = vec![];
    for _ in 0..10_000 {
        if let Ok(t) = std::thread::Builder::new().spawn(|| std::thread::sleep(Duration::from_secs(1))) {
            tables.push(t);
        }
    }
    println!("~ {} threads", tables.len());
    for t in tables {
        t.join().unwrap();
    }
    println!("~ {:?}", clock.elapsed());
    memory();
}

#[cfg(feature = "tokio")]
async fn wait(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

#[cfg(feature = "tokio")]
async fn asleep() {
    std::thread::sleep(Duration::from_millis(100));
}

#[cfg(feature = "tokio")]
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let clock = Instant::now();
    wait(300).await;
    wait(200).await;
    println!("~ one after another: {:?}", clock.elapsed());

    let clock = Instant::now();
    tokio::join!(wait(300), wait(200));
    println!("~ at the same time: {:?}", clock.elapsed());

    let clock = Instant::now();
    let tables: Vec<_> = (0..10).map(|_| tokio::spawn(asleep())).collect();
    for t in tables {
        t.await.unwrap();
    }
    println!("~ ten that sleep for 100 ms: {:?}", clock.elapsed());

    let clock = Instant::now();
    let mut tables = vec![];
    for _ in 0..10_000 {
        tables.push(tokio::spawn(wait(1000)));
    }
    for t in tables {
        t.await.unwrap();
    }
    println!("~ ten thousand tables: {:?}", clock.elapsed());
    memory();
}

fn memory() {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    for l in s.lines().filter(|l| l.starts_with("VmPeak") || l.starts_with("VmHWM")) {
        println!("~ {l}");
    }
    println!("{}", s.lines().find(|l| l.starts_with("Threads")).unwrap());
}
