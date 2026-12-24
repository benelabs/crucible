use axum::{routing::get, Router};
use backend::workers::{spawn_supervised, ShutdownCoordinator};
use std::{
    convert::Infallible,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};
use tokio::sync::{oneshot, Notify};

#[tokio::test]
async fn worker_exit_restarts_without_taking_http_listener_offline() {
    let coordinator = ShutdownCoordinator::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let worker_handle = spawn_supervised("test-worker", coordinator.subscribe(), {
        let runs = runs.clone();
        move || {
            runs.fetch_add(1, Ordering::SeqCst);
            async { Ok::<(), Infallible>(()) }
        }
    });
    coordinator.register(worker_handle).await;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (server_shutdown_tx, server_shutdown_rx) = oneshot::channel();
    let app = Router::new().route("/", get(|| async { "server is alive" }));
    let server = tokio::spawn(axum::serve(listener, app).with_graceful_shutdown(async {
        let _ = server_shutdown_rx.await;
    }));

    tokio::time::timeout(Duration::from_secs(4), async {
        while runs.load(Ordering::SeqCst) < 2 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("worker should restart after its first normal exit");

    let response = reqwest::get(format!("http://{address}/"))
        .await
        .expect("HTTP listener should remain available after worker exit");
    assert_eq!(response.status(), reqwest::StatusCode::OK);
    assert_eq!(response.text().await.unwrap(), "server is alive");

    let _ = server_shutdown_tx.send(());
    server.await.unwrap().unwrap();
    coordinator
        .shutdown_with_grace(Duration::from_secs(2))
        .await;
}

#[tokio::test]
async fn shutdown_cancels_supervised_children() {
    let coordinator = ShutdownCoordinator::new();
    let started = Arc::new(Notify::new());
    let worker_handle = spawn_supervised("blocking-test-worker", coordinator.subscribe(), {
        let started = started.clone();
        move || {
            let started = started.clone();
            async move {
                started.notify_one();
                std::future::pending::<Result<(), Infallible>>().await
            }
        }
    });
    coordinator.register(worker_handle).await;
    started.notified().await;

    tokio::time::timeout(
        Duration::from_millis(500),
        coordinator.shutdown_with_grace(Duration::from_secs(1)),
    )
    .await
    .expect("supervised child should stop promptly when shutdown is signaled");
}

#[tokio::test]
async fn supervised_child_restarts_after_a_panic() {
    let coordinator = ShutdownCoordinator::new();
    let runs = Arc::new(AtomicUsize::new(0));
    let worker_handle = spawn_supervised("panicking-test-worker", coordinator.subscribe(), {
        let runs = runs.clone();
        move || {
            let run = runs.fetch_add(1, Ordering::SeqCst);
            async move {
                if run == 0 {
                    panic!("simulated worker panic");
                }
                std::future::pending::<Result<(), Infallible>>().await
            }
        }
    });
    coordinator.register(worker_handle).await;

    tokio::time::timeout(Duration::from_secs(3), async {
        while runs.load(Ordering::SeqCst) < 2 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("supervisor should restart after a panic");

    coordinator
        .shutdown_with_grace(Duration::from_secs(2))
        .await;
}
