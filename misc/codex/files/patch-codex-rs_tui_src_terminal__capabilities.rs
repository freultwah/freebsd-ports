--- codex-rs/tui/src/terminal_capabilities.rs.orig
+++ codex-rs/tui/src/terminal_capabilities.rs
@@ -294,4 +294,15 @@
-#[cfg(not(target_os = "linux"))]
+#[cfg(target_os = "freebsd")]
+pub(crate) fn detect_primary_selection() -> std::sync::Arc<std::sync::atomic::AtomicBool> {
+    let available = std::env::var_os("DISPLAY").is_some()
+        && std::env::var_os("WAYLAND_DISPLAY").is_none()
+        && !is_ssh_session()
+        && !is_tmux_session()
+        && !is_wsl_session()
+        && !matches!(paste_owner(), PasteOwner::Terminal(_));
+    std::sync::Arc::new(std::sync::atomic::AtomicBool::new(available))
+}
+
+#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
 pub(crate) fn detect_primary_selection() -> std::sync::Arc<std::sync::atomic::AtomicBool> {
     Default::default()
 }
