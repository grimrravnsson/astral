// runtime.rs - Runtime pour A.S.T.R.A.L

use std::alloc::{alloc, dealloc, Layout};
use std::ptr;

/// Allocateur global pour A.S.T.R.A.L
pub struct AstralAllocator;

unsafe impl std::alloc::GlobalAlloc for AstralAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: AstralAllocator = AstralAllocator;

/// Gestionnaire de panic
#[cfg(not(test))]
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! {
    #[cfg(feature = "std")]
    {
        eprintln!("ASTRAL PANIC: {}", info);
        std::process::exit(1);
    }

    #[cfg(not(feature = "std"))]
    {
        // Pour les environnements no_std (kernel/embedded)
        loop {}
    }
}

/// Support pour les allocations dynamiques
pub mod heap {
    use super::*;

    /// Allouer de la mémoire
    pub unsafe fn allocate(size: usize, align: usize) -> *mut u8 {
        let layout = Layout::from_size_align_unchecked(size, align);
        alloc(layout)
    }

    /// Libérer de la mémoire
    pub unsafe fn deallocate(ptr: *mut u8, size: usize, align: usize) {
        let layout = Layout::from_size_align_unchecked(size, align);
        dealloc(ptr, layout)
    }

    /// Réallouer de la mémoire
    pub unsafe fn reallocate(
        ptr: *mut u8,
        old_size: usize,
        new_size: usize,
        align: usize,
    ) -> *mut u8 {
        let old_layout = Layout::from_size_align_unchecked(old_size, align);
        let new_layout = Layout::from_size_align_unchecked(new_size, align);

        let new_ptr = alloc(new_layout);
        if !new_ptr.is_null() {
            ptr::copy_nonoverlapping(ptr, new_ptr, old_size.min(new_size));
            dealloc(ptr, old_layout);
        }
        new_ptr
    }
}

/// Support pour les opérations atomiques
pub mod atomic {
    use std::sync::atomic::{AtomicUsize, Ordering};

    pub struct AtomicCounter {
        value: AtomicUsize,
    }

    impl AtomicCounter {
        pub const fn new(value: usize) -> Self {
            AtomicCounter {
                value: AtomicUsize::new(value),
            }
        }

        pub fn increment(&self) -> usize {
            self.value.fetch_add(1, Ordering::SeqCst)
        }

        pub fn decrement(&self) -> usize {
            self.value.fetch_sub(1, Ordering::SeqCst)
        }

        pub fn load(&self) -> usize {
            self.value.load(Ordering::SeqCst)
        }

        pub fn store(&self, value: usize) {
            self.value.store(value, Ordering::SeqCst);
        }
    }
}

/// Support pour le multithreading
pub mod threading {
    use std::sync::{Arc, Mutex};
    use std::thread;

    pub struct ThreadPool {
        workers: Vec<thread::JoinHandle<()>>,
    }

    impl ThreadPool {
        pub fn new(size: usize) -> Self {
            let mut workers = Vec::with_capacity(size);

            for _ in 0..size {
                let handle = thread::spawn(|| {
                    // Worker thread logic
                });
                workers.push(handle);
            }

            ThreadPool { workers }
        }

        pub fn execute<F>(&self, f: F)
        where
            F: FnOnce() + Send + 'static,
        {
            // Enqueue task
            thread::spawn(f);
        }
    }
}

/// Support pour les timers
pub mod time {
    use std::time::{Duration, Instant};

    pub fn now() -> Instant {
        Instant::now()
    }

    pub fn elapsed(start: Instant) -> Duration {
        start.elapsed()
    }

    pub fn sleep(duration: Duration) {
        std::thread::sleep(duration);
    }
}
