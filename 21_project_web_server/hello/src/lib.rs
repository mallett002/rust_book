use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};

// TODO: left off https://doc.rust-lang.org/book/ch21-03-graceful-shutdown-and-cleanup.html#signaling-to-the-threads-to-stop-listening-for-jobs - Listing 21-24

// Job has a closure to run
// Workers pull jobs from threadpool
// Worker gets the closure from the job and passes it as the closure for the spawn

// 1. The ThreadPool creates a channel and holds on to the sender.
// 2. Each Worker holds on to the receiver.
// 3. We’ll create a new Job struct that will hold the closures we want to send down the channel.
// 4. The ThreadPool's execute method sends the job it wants to execute through the sender.
// 5. In its thread, the Worker loops over its receiver and executes the closures of any jobs it receives.

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

// Deprecated:
// struct PoolCreationError {
//     size: usize,
//     message: String,
// }

impl ThreadPool {
    /// Create a new ThreadPool.
    ///
    /// The size is the number of threads in the pool.
    ///
    /// # Panics
    ///
    /// The `new` function will panic if the size is zero.
    pub fn new(size: usize) -> ThreadPool {
        // Deprecated:
        // ThreadPool::build(size).unwrap_or_else(|e| panic!("{}", e.message))

        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();

        // Receiver = worker. Multiple workers pulling from queue. 1 worker at a time can mutate
        // receiver. A message processed only once
        let receiver = Arc::new(Mutex::new(receiver));

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool { workers, Some(sender) }
    }

    // Deprecated:
    // fn build(size: usize) -> Result<ThreadPool, PoolCreationError> {
    //     if size <= 0 {
    //         return Err(PoolCreationError {
    //             size,
    //             message: String::from("Pool size required to be larger than zero"),
    //         });
    //     }
    //
    //     Ok(ThreadPool {})
    // }

    // FnOnce: The closure can be called exactly once.
    // Send: The closure can safely be transferred to another thread.
    // 'static: The closure cannot borrow data that might disappear
    // before the thread finishes.
    //
    // 'static does NOT mean the closure lives for the full program.
    // It means any references it contains must be 'static.
    // In practice, this often means the closure owns its captured data.
    //
    // The execute just sends the job (function) to the queue (channel)
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

// When threadpool dropped, override Drop to:
//  - Drop the sender (which closes channel)
//  - Join all threads so they can finish their work - join waits until all threads finish
impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in &mut self.workers.drain(..) {
            println!("Shutting down worker {}", worker.id);

            worker.thread.join().unwrap();
        }
    }
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                // Mutex: allows only 1 worker at a time is trying to request a job

                let message = receiver
                    .lock()
                    .expect("Failure to lock receiver. Potentially in poisoned state")
                    .recv(); // pause execution until we get a job to process

                match message {
                    Ok(job) => {
                        println!("Worker {id} got a job; executing.");
                        job();
                    },
                    Err(_) => {
                        println!("Worker {id} disconnected; shutting down.");
                        break;
                        // Threads will finish - ThreadPool.drop calls join on them.
                    }
                }
            }
        });

        Worker { id, thread }
    }
}
