use media_manager::ui::MediaManager;
use tracing_subscriber;

fn main() -> iced::Result {
    // Initialize logging with filter to reduce wgpu D3D12 noise
    // These D3D12 resource state errors are common on Windows and usually harmless
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| {
            tracing_subscriber::EnvFilter::new("warn")
                .add_directive("wgpu_hal::auxil::dxgi::exception=off".parse().unwrap())
                .add_directive("wgpu_hal=warn".parse().unwrap())
        });

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    iced::application(
        MediaManager::title,
        MediaManager::update,
        MediaManager::view,
    )
    .run_with(MediaManager::new)
}
