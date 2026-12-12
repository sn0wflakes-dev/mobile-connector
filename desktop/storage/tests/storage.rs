use std::sync::Mutex;
use storage::{
    ApplicationPath, Config,
    paired::{self, PairedRecord},
};
use tempfile::tempdir;

static ENV_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn test_full_storage_lifecycle() {
    let _guard = ENV_LOCK.lock().unwrap();
    let dir = tempdir().unwrap();

    unsafe {
        std::env::set_var("CONNECTR_HOME", dir.path());
    }

    // 1. Initialize paths
    let paths = ApplicationPath::init().unwrap();

    // 2. Create default config at the resolved config_file path
    let cfg = Config::load_or_create(paths.config_file()).unwrap();
    assert_eq!(cfg.listen_addr().unwrap().port(), 8443);

    // 3. Save, load, and clear paired record at the resolved paired path
    let fp = "3F:A9:0C:7B:E2:41:D8:96:5A:1E:B3:70:C4:2D:88:F1:06:9B:E5:3A:7C:D2:14:A0:6F:BB:59:E8:23:C1:4D:90";
    let record = PairedRecord::new(fp, "Workstation");

    paired::save(paths.paired(), &record).unwrap();
    let loaded = paired::load(paths.paired()).unwrap();
    assert_eq!(loaded.fp(), fp);

    paired::clear(paths.paired()).unwrap();
    assert!(paired::load(paths.paired()).is_none());

    unsafe {
        std::env::remove_var("CONNECTR_HOME");
    }
}
