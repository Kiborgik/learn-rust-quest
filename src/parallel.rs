use std::panic::resume_unwind;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub fn in_parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    let help = || {
        while let Some((place, item)) = items.iter().enumerate().nth(next.fetch_add(1, Ordering::Relaxed)) {
            let result = work(item);
            done.lock().unwrap().push((place, result));
        }
    };
    let helpers = thread::available_parallelism().map_or(1, usize::from).min(items.len());
    let name = thread::current().name().unwrap_or_default().to_string();
    thread::scope(|scope| {
        for _ in 1..helpers {
            let _ = thread::Builder::new().name(name.clone()).spawn_scoped(scope, help);
        }
        help();
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(place, _)| *place);
    done.into_iter().map(|(_, result)| result).collect()
}

fn named() -> thread::Builder {
    thread::Builder::new().name(thread::current().name().unwrap_or("worker").to_string())
}

pub fn apart(work: impl FnOnce() + Send + 'static) {
    let _ = named().spawn(work);
}

pub fn alongside<R: Send>(work: impl FnOnce() -> R + Send, meanwhile: impl FnOnce(&dyn Fn() -> bool)) -> R {
    thread::scope(|scope| {
        let job = named().spawn_scoped(scope, work).expect("a thread starts");
        meanwhile(&|| !job.is_finished());
        job.join().unwrap_or_else(|panic| resume_unwind(panic))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_their_order() {
        let items: Vec<u64> = (0..100).collect();
        let doubled = in_parallel(&items, |n| {
            thread::sleep(std::time::Duration::from_micros(100 - n));
            n * 2
        });
        assert!(doubled.iter().copied().eq((0..100).map(|n| n * 2)));
        assert!(in_parallel(&[] as &[u64], |n| *n).is_empty());
    }

    #[test]
    fn helpers_have_the_name_of_their_caller() {
        let names = in_parallel(&[(); 40], |()| thread::current().name().map(String::from));
        assert!(names.iter().all(|name| name.as_deref() == thread::current().name()));
    }
}
