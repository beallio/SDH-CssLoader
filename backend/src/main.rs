#[tokio::main]
async fn main() -> std::io::Result<()> {
    use css_loader_backend::rpc;

    decky_plugin::Plugin::new()
        .method("fetch_theme_path", |c, a| rpc(c, a, "fetch_theme_path"))
        .method("get_home_path", |c, a| rpc(c, a, "get_home_path"))
        .method("prepare_theme", |c, a| rpc(c, a, "prepare_theme"))
        .method("commit_theme", |c, a| rpc(c, a, "commit_theme"))
        .method("discard_theme", |c, a| rpc(c, a, "discard_theme"))
        .method("fetch_store", |c, a| rpc(c, a, "fetch_store"))
        .method("get_last_load_errors", |c, a| {
            rpc(c, a, "get_last_load_errors")
        })
        .method("get_themes", |c, a| rpc(c, a, "get_themes"))
        .method("reset", |c, a| rpc(c, a, "reset"))
        .method("enable_server", |c, a| rpc(c, a, "enable_server"))
        .method("disable_server", |c, a| rpc(c, a, "disable_server"))
        .method("get_server_state", |c, a| rpc(c, a, "get_server_state"))
        .method("get_watch_state", |c, a| rpc(c, a, "get_watch_state"))
        .method("get_backend_version", |c, a| {
            rpc(c, a, "get_backend_version")
        })
        .method("dummy_function", |c, a| rpc(c, a, "dummy_function"))
        .method("fetch_class_mappings", |c, a| {
            rpc(c, a, "fetch_class_mappings")
        })
        .method("get_mapping_status", |c, a| rpc(c, a, "get_mapping_status"))
        .method("get_class_names", |c, a| rpc(c, a, "get_class_names"))
        .method("is_standalone", |c, a| rpc(c, a, "is_standalone"))
        .method("set_theme_state", |c, a| rpc(c, a, "set_theme_state"))
        .method("set_patch_of_theme", |c, a| rpc(c, a, "set_patch_of_theme"))
        .method("set_component_of_theme_patch", |c, a| {
            rpc(c, a, "set_component_of_theme_patch")
        })
        .method("download_theme_from_url", |c, a| {
            rpc(c, a, "download_theme_from_url")
        })
        .method("import_image", |c, a| rpc(c, a, "import_image"))
        .method("delete_theme", |c, a| rpc(c, a, "delete_theme"))
        .method("store_read", |c, a| rpc(c, a, "store_read"))
        .method("store_write", |c, a| rpc(c, a, "store_write"))
        .method("toggle_watch_state", |c, a| rpc(c, a, "toggle_watch_state"))
        .method("generate_preset_theme", |c, a| {
            rpc(c, a, "generate_preset_theme")
        })
        .method("generate_preset_theme_from_theme_names", |c, a| {
            rpc(c, a, "generate_preset_theme_from_theme_names")
        })
        .on_main(|context| async move { css_loader_backend::run(context).await })
        .run()
        .await
}
