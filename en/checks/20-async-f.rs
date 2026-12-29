// section 9: a cook who sleeps until the bell rings
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

struct Bell(Thread);

impl Wake for Bell {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn kitchen<F: Future>(recipe: F) -> F::Output {
    let mut recipe = pin!(recipe);
    let bell = Arc::new(Bell(thread::current())).into();
    let mut context = Context::from_waker(&bell);
    loop {
        match recipe.as_mut().poll(&mut context) {
            Poll::Ready(dish) => return dish,
            Poll::Pending => thread::park(),
        }
    }
}

static QUESTIONS: AtomicU64 = AtomicU64::new(0);

// an oven: the first time, it leaves someone in charge of ringing the bell
struct Oven {
    up_to: Instant,
    in_charge: bool,
}

impl Future for Oven {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context) -> Poll<&'static str> {
        QUESTIONS.fetch_add(1, Ordering::Relaxed);
        let missing = self.up_to.saturating_duration_since(Instant::now());
        if missing.is_zero() {
            return Poll::Ready("sponge cake");
        }
        if !self.in_charge {
            self.in_charge = true;
            let bell = context.waker().clone();
            thread::spawn(move || {
                thread::sleep(missing);
                bell.wake();
            });
        }
        Poll::Pending
    }
}

fn oven() -> Oven {
    Oven { up_to: Instant::now() + Duration::from_secs(1), in_charge: false }
}

fn main() {
    println!("{}", kitchen(oven()));
    println!("{} questions", QUESTIONS.swap(0, Ordering::Relaxed));
    // the one from before: it never stops asking
    let mut h = Box::pin(oven());
    let mut context = Context::from_waker(Waker::noop());
    while h.as_mut().poll(&mut context).is_pending() {}
    println!("~ {} questions", QUESTIONS.load(Ordering::Relaxed));
}
