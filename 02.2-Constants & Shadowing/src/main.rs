fn main() {
    const APP_NAME: &str = "Rust Learning";
    const MAX_LOGIN_ATTEMPTS: u32 = 5;
    let username = "Ciko";
    let version = "1.0.0";
    let version = version.to_owned() + " - stable";
    let mut login_attempts = 0;
    login_attempts += 2;
    println!(
        "App Name: {}, MAX_LOGIN_ATTEMPTS: {}, Version: {}, Username: {}, Login Attempts: {}",
        APP_NAME, MAX_LOGIN_ATTEMPTS, version, username, login_attempts
    );
}
