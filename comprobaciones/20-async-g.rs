// apartado 6: diez mil hilos, y las mismas diez mil mesas con Tokio (con cargo, en .ordenes)
#![allow(unexpected_cfgs)]

use std::time::{Duration, Instant};

#[cfg(not(feature = "tokio"))]
fn main() {
    let reloj = Instant::now();
    let mut mesas = vec![];
    for _ in 0..10_000 {
        if let Ok(m) = std::thread::Builder::new().spawn(|| std::thread::sleep(Duration::from_secs(1))) {
            mesas.push(m);
        }
    }
    println!("~ {} hilos", mesas.len());
    for m in mesas {
        m.join().unwrap();
    }
    println!("~ {:?}", reloj.elapsed());
    memoria();
}

#[cfg(feature = "tokio")]
async fn espera(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

#[cfg(feature = "tokio")]
async fn dormida() {
    std::thread::sleep(Duration::from_millis(100));
}

#[cfg(feature = "tokio")]
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let reloj = Instant::now();
    espera(300).await;
    espera(200).await;
    println!("~ una detrás de otra: {:?}", reloj.elapsed());

    let reloj = Instant::now();
    tokio::join!(espera(300), espera(200));
    println!("~ a la vez: {:?}", reloj.elapsed());

    let reloj = Instant::now();
    let mesas: Vec<_> = (0..10).map(|_| tokio::spawn(dormida())).collect();
    for m in mesas {
        m.await.unwrap();
    }
    println!("~ diez que se duermen 100 ms: {:?}", reloj.elapsed());

    let reloj = Instant::now();
    let mut mesas = vec![];
    for _ in 0..10_000 {
        mesas.push(tokio::spawn(espera(1000)));
    }
    for m in mesas {
        m.await.unwrap();
    }
    println!("~ diez mil mesas: {:?}", reloj.elapsed());
    memoria();
}

fn memoria() {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    for l in s.lines().filter(|l| l.starts_with("VmPeak") || l.starts_with("VmHWM")) {
        println!("~ {l}");
    }
    println!("{}", s.lines().find(|l| l.starts_with("Threads")).unwrap());
}
