// Uma janela só: barra lateral (WebView local com os botões) + um WebView por
// conta do WhatsApp Web, lado a lado. Apenas a conta selecionada fica visível;
// as contas usadas recentemente continuam carregadas em segundo plano (até
// MAX_CONTAS_CARREGADAS); as mais antigas são descarregadas para economizar
// memória. Cada conta tem seu próprio diretório de dados (cookies, IndexedDB,
// localStorage), então as sessões ficam isoladas e não exigem novo login ao
// recarregar. Não há automação: só hospedamos o web.whatsapp.com oficial.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::VecDeque;
use std::sync::Mutex;

use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, WebviewBuilder, WebviewUrl,
    WindowBuilder, WindowEvent,
};

const NUM_CONTAS: u32 = 10;
const MAX_CONTAS_CARREGADAS: usize = 3;
const SIDEBAR_W: f64 = 180.0;
const MAIN: &str = "main";
const SIDEBAR: &str = "sidebar";
const WHATSAPP_URL: &str = "https://web.whatsapp.com/";

/// Contas com WebView criado, da menos para a mais usada recentemente.
#[derive(Default)]
struct Carregadas(Mutex<VecDeque<u32>>);

fn conta_label(id: u32) -> String {
    format!("conta-{id}")
}

/// Reposiciona a barra lateral e todos os WebViews de conta para caber na janela.
fn layout(app: &AppHandle) {
    let Some(win) = app.get_window(MAIN) else {
        return;
    };
    let Ok(phys) = win.inner_size() else {
        return;
    };
    let scale = win.scale_factor().unwrap_or(1.0);
    let size = phys.to_logical::<f64>(scale);

    if let Some(side) = app.get_webview(SIDEBAR) {
        let _ = side.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = side.set_size(LogicalSize::new(SIDEBAR_W, size.height));
    }

    let content_w = (size.width - SIDEBAR_W).max(0.0);
    for id in 1..=NUM_CONTAS {
        if let Some(wv) = app.get_webview(&conta_label(id)) {
            let _ = wv.set_position(LogicalPosition::new(SIDEBAR_W, 0.0));
            let _ = wv.set_size(LogicalSize::new(content_w, size.height));
        }
    }
}

#[tauri::command]
async fn switch_account(app: AppHandle, id: u32) -> Result<(), String> {
    if !(1..=NUM_CONTAS).contains(&id) {
        return Err(format!("conta inválida: {id}"));
    }

    let win = app
        .get_window(MAIN)
        .ok_or("janela principal não encontrada")?;
    let label = conta_label(id);

    // Mantém no máximo MAX_CONTAS_CARREGADAS WebViews: descarrega as menos
    // usadas antes de criar uma nova. A conta escolhida vira a mais recente.
    {
        let carregadas = app.state::<Carregadas>();
        let mut ordem = carregadas.0.lock().map_err(|e| e.to_string())?;
        ordem.retain(|&x| x != id);
        while ordem.len() >= MAX_CONTAS_CARREGADAS {
            if let Some(antiga) = ordem.pop_front() {
                if let Some(wv) = app.get_webview(&conta_label(antiga)) {
                    wv.close().map_err(|e| e.to_string())?;
                }
            }
        }
        ordem.push_back(id);
    }

    // Cria o WebView da conta na primeira vez que ela é selecionada.
    if app.get_webview(&label).is_none() {
        let data_dir = app
            .path()
            .app_data_dir()
            .map_err(|e| e.to_string())?
            .join("contas")
            .join(id.to_string());
        std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;

        let url: tauri::Url = WHATSAPP_URL.parse().map_err(|e| format!("{e}"))?;
        let builder = WebviewBuilder::new(&label, WebviewUrl::External(url))
            .data_directory(data_dir);

        win.add_child(
            builder,
            LogicalPosition::new(SIDEBAR_W, 0.0),
            LogicalSize::new(100.0, 100.0),
        )
        .map_err(|e| e.to_string())?;
    }

    // Mostra só a conta escolhida; as outras carregadas ficam ocultas.
    for other in 1..=NUM_CONTAS {
        if let Some(wv) = app.get_webview(&conta_label(other)) {
            let r = if other == id { wv.show() } else { wv.hide() };
            r.map_err(|e| e.to_string())?;
        }
    }

    layout(&app);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(Carregadas::default())
        .invoke_handler(tauri::generate_handler![switch_account])
        .setup(|app| {
            let win = WindowBuilder::new(app, MAIN)
                .title("Multi WhatsApp")
                .inner_size(1200.0, 800.0)
                .min_inner_size(640.0, 400.0)
                .build()?;

            win.add_child(
                WebviewBuilder::new(SIDEBAR, WebviewUrl::App("index.html".into())),
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(SIDEBAR_W, 800.0),
            )?;

            let handle = app.handle().clone();
            win.on_window_event(move |event| {
                if let WindowEvent::Resized(_) = event {
                    layout(&handle);
                }
            });

            layout(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o aplicativo");
}
