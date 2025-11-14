use tracing::Level;

fn main() {
    // initialize
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    // explicit parent
    // -----------------
    let parent = tracing::info_span!("parent");
    let child = tracing::info_span!(parent: &parent, "child");

    {
        let _guard = child.enter();
        tracing::info!("inside chid span");
    }

    {
        let _guard = parent.enter();
        tracing::info!("inside parent span");
    }

    // child
    // -----------------
    // let parent = tracing::info_span!("parent");
    // let _guard = parent.enter();
    // tracing::info!("inside parent span");
    //
    // let child = tracing::info_span!("child");
    // let _child_guard = child.enter();
    // tracing::info!("inside child span");
    //
    // drop(_child_guard);
    // tracing::info!("back in parent span");
    //
    // drop(_guard);
    // tracing::info!("outsite all spans");

    // follows from
    // -----------------
    // tracing::info!("starting message queue");
    //
    // let producer_span = tracing::info_span!("produce", message_id = 12345);
    // {
    //     let _guard = producer_span.enter();
    //     tracing::info!("producer creating message");
    //     tracing::info!("producer serializing payload");
    //     std::thread::sleep(std::time::Duration::from_millis(50));
    //
    //     tracing::info!("producer message sent to queue");
    // }
    // tracing::info!("message in transit through queue");
    // std::thread::sleep(std::time::Duration::from_millis(100));
    //
    // let consumer_span = tracing::info_span!("consume", message_id = 12345);
    // consumer_span.follows_from(&producer_span);
    // {
    //     let _guard = consumer_span.enter();
    //     tracing::info!("consumer message received from queue");
    //     tracing::info!("consumer deserializing payload");
    //     std::thread::sleep(std::time::Duration::from_millis(80));
    //
    //     tracing::info!("consumer processing message ");
    //     tracing::info!("consumer message processed successfully");
    // }
}

// defereed field recording
// -----------------
// #[tracing::instrument(fields(result, duration_ms))]
// fn expensive_operation(input: &str) -> Result<String, &'static str> {
//     let start = std::time::Instant::now();
//
//     let result = if input.is_empty() {
//         Err("empty input")
//     } else {
//         Ok(format!("processed: {input}"))
//     };
//
//     tracing::Span::current()
//         .record("result", tracing::field::display(&format!("{result:?}")))
//         .record("duration_ms", start.elapsed().as_millis() as u64);
//
//     result
// }

// span hierarchy
// -----------------
// #[tracing::instrument]
// fn handle_request(user_id: u64) {
//     tracing::info!("handling user request");
//
//     authenticate_user(user_id);
//     process_business_logic();
// }
//
// #[tracing::instrument]
// fn authenticate_user(user_id: u64) {
//     tracing::info!("authenticating user");
//
//     std::thread::sleep(std::time::Duration::from_millis(100));
// }
//
// #[tracing::instrument]
// fn process_business_logic() {
//     tracing::info!("processing business logic");
// }
