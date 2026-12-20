#[tauri::command]
fn greet(name: &str) -> String {
    format!("안녕하세요, {}님!", name.trim())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("Tauri 애플리케이션 실행에 실패했습니다.");
}
