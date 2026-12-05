use tauri_sqlite_skeleton_lib::sync::{run, SyncCommand};

fn main() {
    let yes = std::env::args().any(|a| a == "--yes");
    let args: Vec<String> = std::env::args().skip(1).filter(|a| a != "--yes").collect();

    let Some(raw) = args.first() else {
        print_usage();
        std::process::exit(1);
    };
    let Some(command) = SyncCommand::parse(raw) else {
        print_usage();
        std::process::exit(1);
    };

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("构建 Tokio 运行时失败");
    runtime.block_on(async {
        if let Err(err) = run(command, yes).await {
            eprintln!("{err}");
            std::process::exit(1);
        }
    });
}

fn print_usage() {
    eprintln!("用法: data-sync <push|pull|checkpoint> [--yes]");
}
