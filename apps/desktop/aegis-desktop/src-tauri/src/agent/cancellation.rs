//! Stopping a turn that is running.
//!
//! The channel between the desktop and the webview runs **one way**: the
//! webview cannot stop work in the desktop by closing it. The desktop
//! would notice on the *next* event — which may be a long way off — and
//! would report it as a failure rather than as a stop.
//!
//! So stopping is a command of its own. The registry holds the turns
//! that are running and how to stop them. A turn is named by the id of
//! the message that began it: the id the frontend minted and sent, and
//! therefore one it knows before the turn starts — so a stop can be
//! routed even before the model has produced anything.
//!
//! The registry knows nothing about turns otherwise. It hands out a
//! **stop** — a signal the turn watches — and it takes the stop back
//! when the turn asks it to.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio::sync::watch;
use uuid::Uuid;

/// The turns that are running.
#[derive(Clone, Default)]
pub struct TurnRegistry {
    inner: Arc<Mutex<HashMap<Uuid, watch::Sender<bool>>>>,
}

impl TurnRegistry {
    /// Register a turn, and hand back the half of its stop that the
    /// turn holds.
    ///
    /// The stop starts out unasked-for: the turn watches it, and the
    /// registry is what asks.
    pub fn register(&self, turn_id: Uuid) -> watch::Receiver<bool> {
        let (sender, receiver) = watch::channel(false);
        self.inner
            .lock()
            .expect("the registry is not poisoned")
            .insert(turn_id, sender);
        receiver
    }

    /// Forget a turn: it has ended, however it ended.
    pub fn forget(&self, turn_id: Uuid) {
        self.inner
            .lock()
            .expect("the registry is not poisoned")
            .remove(&turn_id);
    }

    /// Stop the turn with this id, if it is running.
    ///
    /// It answers whether there was a turn to stop: a stop that arrives
    /// after the turn has ended has nothing to do, and that is not a
    /// failure.
    pub fn stop(&self, turn_id: Uuid) -> bool {
        let sender = self
            .inner
            .lock()
            .expect("the registry is not poisoned")
            .remove(&turn_id);
        match sender {
            Some(sender) => {
                let _ = sender.send(true);
                true
            }
            None => false,
        }
    }
}

/// The future that resolves when the turn is asked to stop.
///
/// The signal is a watch channel: the turn watches it, and it can also
/// read it — so a turn that was stopped before it began knows it at
/// once.
pub async fn watch_cancel(mut receiver: watch::Receiver<bool>) {
    while !*receiver.borrow() {
        if receiver.changed().await.is_err() {
            // The turn's stop is gone: there is nothing left to watch.
            return;
        }
    }
}

/// Forgets the turn when it ends, however it ends.
///
/// The guard is the turn's own: it drops when the turn does.
pub struct TurnGuard {
    registry: TurnRegistry,
    turn_id: Uuid,
}

impl TurnGuard {
    /// Guard the turn until it ends.
    pub fn new(registry: TurnRegistry, turn_id: Uuid) -> Self {
        Self { registry, turn_id }
    }
}

impl Drop for TurnGuard {
    fn drop(&mut self) {
        self.registry.forget(self.turn_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_stop_ends_the_turn_that_is_running() {
        let registry = TurnRegistry::default();
        let turn_id = Uuid::new_v4();
        let receiver = registry.register(turn_id);

        assert!(!*receiver.borrow());
        assert!(registry.stop(turn_id));

        // The turn's stop resolves.
        watch_cancel(receiver.clone()).await;
        assert!(*receiver.borrow());
    }

    #[tokio::test]
    async fn a_stop_for_a_turn_that_is_not_running_has_nothing_to_do() {
        let registry = TurnRegistry::default();

        assert!(!registry.stop(Uuid::new_v4()));
    }

    #[tokio::test]
    async fn a_turn_that_ended_is_forgotten() {
        let registry = TurnRegistry::default();
        let turn_id = Uuid::new_v4();
        registry.register(turn_id);

        registry.forget(turn_id);

        assert!(!registry.stop(turn_id));
    }
}
