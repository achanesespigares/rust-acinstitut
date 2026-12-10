// apartado 9: un cocinero que duerme hasta que suena el timbre
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

struct Timbre(Thread);

impl Wake for Timbre {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn cocina<F: Future>(receta: F) -> F::Output {
    let mut receta = pin!(receta);
    let timbre = Arc::new(Timbre(thread::current())).into();
    let mut contexto = Context::from_waker(&timbre);
    loop {
        match receta.as_mut().poll(&mut contexto) {
            Poll::Ready(plato) => return plato,
            Poll::Pending => thread::park(),
        }
    }
}

static PREGUNTAS: AtomicU64 = AtomicU64::new(0);

// un horno: la primera vez, deja a alguien encargado de tocar el timbre
struct Horno {
    hasta: Instant,
    encargado: bool,
}

impl Future for Horno {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, contexto: &mut Context) -> Poll<&'static str> {
        PREGUNTAS.fetch_add(1, Ordering::Relaxed);
        let falta = self.hasta.saturating_duration_since(Instant::now());
        if falta.is_zero() {
            return Poll::Ready("bizcocho");
        }
        if !self.encargado {
            self.encargado = true;
            let timbre = contexto.waker().clone();
            thread::spawn(move || {
                thread::sleep(falta);
                timbre.wake();
            });
        }
        Poll::Pending
    }
}

fn horno() -> Horno {
    Horno { hasta: Instant::now() + Duration::from_secs(1), encargado: false }
}

fn main() {
    println!("{}", cocina(horno()));
    println!("{} preguntas", PREGUNTAS.swap(0, Ordering::Relaxed));
    // el de antes: pregunta sin parar
    let mut h = Box::pin(horno());
    let mut contexto = Context::from_waker(Waker::noop());
    while h.as_mut().poll(&mut contexto).is_pending() {}
    println!("~ {} preguntas", PREGUNTAS.load(Ordering::Relaxed));
}
