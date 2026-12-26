---
skill: Choosing a tool | Return a result if you can. Share a value only if you must.
must: thread
---
# The Beekeeper's Tools

> Here are five small jobs. For each one you choose the right tool.

You know threads, scopes, channels, locks and atomics. Which one fits? There is no code to start with. For most jobs there is more than one good answer.

## Task

- `parallel_word_count(texts: &[&str]) -> BTreeMap<String, usize>` counts words in lowercase, one thread per text. No lock needed: each thread returns its own map, and you add them up.
- `pipeline(numbers: Vec<u64>) -> u64` has two threads in a row. The first squares each number, the second passes on only the even ones. Sum up what comes out.
- `run_jobs(jobs: Vec<u64>, workers: usize) -> Vec<u64>` puts the jobs into one queue. Every worker takes a job, doubles it, stores the result, and stops when the queue is empty. Return the results sorted.
- `try_all(inputs: &[&str]) -> Result<u64, String>` parses each text in its own thread and adds them up. The error is "bad input: x", for the first bad one in the list.
- `race(n: u32) -> u32` lets `n` threads count to 1000 on one counter. The result is always n × 1000.

## Checks

```checks
word_count
    let m = parallel_word_count(&["the bee", "The queen  the hive", "bee BEE"]);
    let v: Vec<(&str, usize)> = m.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    v == vec![("bee", 3), ("hive", 1), ("queen", 1), ("the", 3)]

the_pipeline
    pipeline(vec![1, 2, 3, 4, 5, 6]) == 56
    pipeline(vec![]) == 0

worker_pool
    let jobs: Vec<u64> = (1..=20).collect();
    let results = run_jobs(jobs, 4);
    let expected: Vec<u64> = (1..=20).map(|x| x * 2).collect();
    results == expected
    run_jobs(vec![], 3) == Vec::<u64>::new()

all_or_the_first_error
    try_all(&["1", "2", "39"]) == Ok(42)
    try_all(&["1", "x", "y"]) == Err(String::from("bad input: x"))
    try_all(&[]) == Ok(0)

the_race
    race(8) == 8000
    race(1) == 1000
```

## Hints

- Word count: `thread::scope(|s| { let bees: Vec<_> = texts.iter().map(|text| s.spawn(move || ...)).collect(); ... })` and join them one by one.
- Pipeline: use two channels. Move each sender into the thread that uses it. Then both loops end by themselves.
- Take a job in its own line, so that the lock opens before the work starts: `let job = queue.lock().unwrap().pop();`. At the end, `done.into_inner().unwrap()` takes the list out of its lock.
- `try_all`: join in order and use `?` on each result. In the thread: `text.parse::<u64>().map_err(|_| format!("bad input: {text}"))`

## Solution

```diff
+use std::collections::BTreeMap;
+use std::sync::Mutex;
+use std::sync::atomic::{AtomicU32, Ordering};
+use std::sync::mpsc;
+use std::thread;
+
+fn parallel_word_count(texts: &[&str]) -> BTreeMap<String, usize> {
+    let mut total = BTreeMap::new();
+    thread::scope(|s| {
+        let bees: Vec<_> = texts
+            .iter()
+            .map(|text| s.spawn(move || text.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>()))
+            .collect();
+        for bee in bees {
+            for word in bee.join().unwrap() {
+                *total.entry(word).or_insert(0) += 1;
+            }
+        }
+    });
+    total
+}
+
+fn pipeline(numbers: Vec<u64>) -> u64 {
+    let (first, squares) = mpsc::channel();
+    let (second, evens) = mpsc::channel();
+    thread::spawn(move || numbers.into_iter().for_each(|n| first.send(n * n).unwrap()));
+    thread::spawn(move || squares.into_iter().filter(|n| n % 2 == 0).for_each(|n| second.send(n).unwrap()));
+    evens.into_iter().sum()
+}
+
+fn run_jobs(jobs: Vec<u64>, workers: usize) -> Vec<u64> {
+    let queue = Mutex::new(jobs);
+    let done = Mutex::new(Vec::new());
+    thread::scope(|s| {
+        for _ in 0..workers {
+            s.spawn(|| {
+                loop {
+                    let job = queue.lock().unwrap().pop();
+                    let Some(job) = job else { return };
+                    done.lock().unwrap().push(job * 2);
+                }
+            });
+        }
+    });
+    let mut results = done.into_inner().unwrap();
+    results.sort();
+    results
+}
+
+fn try_all(inputs: &[&str]) -> Result<u64, String> {
+    thread::scope(|s| {
+        let tries: Vec<_> = inputs
+            .iter()
+            .map(|text| s.spawn(move || text.parse::<u64>().map_err(|_| format!("bad input: {text}"))))
+            .collect();
+        let mut sum = 0;
+        for one in tries {
+            sum += one.join().unwrap()?;
+        }
+        Ok(sum)
+    })
+}
+
+fn race(n: u32) -> u32 {
+    let counter = AtomicU32::new(0);
+    thread::scope(|s| {
+        for _ in 0..n {
+            s.spawn(|| (0..1000).for_each(|_| _ = counter.fetch_add(1, Ordering::Relaxed)));
+        }
+    });
+    counter.load(Ordering::Relaxed)
+}
+
 fn main() {
```

## Quiz

What does Rust promise for threads, before the program even runs?

- [ ] no deadlocks
- [x] no data races
- [ ] threads end in the order they started
- [ ] no bugs with timing

In safe Rust, two threads can't change the same memory without a lock or an atomic. But a deadlock is still possible. You see one in the next quest.
