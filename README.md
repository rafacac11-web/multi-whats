# Multi WhatsApp

Abre várias contas do WhatsApp Web numa única janela, cada uma com sessão isolada.

O app não faz automação: ele só hospeda o `https://web.whatsapp.com/` oficial, uma conta por vez na tela.

## Para quem é útil

- Quem usa **duas ou mais contas** de WhatsApp no computador, por exemplo uma pessoal e uma de trabalho.
- Quem atende clientes ou gerencia vários números e não quer alternar entre abas de navegador ou perfis.
- Quem quer manter cada conta isolada, sem misturar cookies e sessões entre elas.

Não é indicado para automação ou envio em massa de mensagens, já que o app não oferece esse tipo de recurso.

## Como foi feito

- **Tauri 2:** framework que empacota uma interface web numa aplicação nativa. No Linux usa o WebKitGTK; no Windows usa o WebView2. O app inteiro tem pouco código e não embute um navegador completo.
- **Backend em Rust** (`src-tauri/src/main.rs`): cria a janela, os WebViews das contas, controla qual fica visível, faz o layout ao redimensionar e gerencia o limite de contas carregadas.
- **Interface em HTML e JavaScript** (`ui/index.html`): só a barra lateral com os 10 botões. Ela chama o comando `switch_account` no backend, que é o único ponto de comunicação entre as duas partes.
- **Estrutura:**
  - `ui/`: a barra lateral.
  - `src-tauri/`: o backend Rust, a configuração do Tauri (`tauri.conf.json`) e as permissões (`capabilities/`).
  - `.github/workflows/`: o build do Windows no GitHub Actions.

## Como funciona

- Uma janela com uma **barra lateral** (botões "Conta 1" a "Conta 10") e a área do WhatsApp Web ao lado.
- Ao clicar numa conta pela primeira vez, o app cria um WebView para ela. A conta selecionada fica visível; as outras carregadas ficam ocultas.
- Cada conta tem a sua própria pasta de dados (cookies, IndexedDB, localStorage). Por isso, as sessões não se misturam e você não precisa escanear o QR code de novo a cada abertura.
- **Limite de memória:** no máximo **3 contas** ficam carregadas ao mesmo tempo (constante `MAX_CONTAS_CARREGADAS` em `src-tauri/src/main.rs`). Quando você abre uma quarta conta, a menos usada recentemente é descarregada. Ao voltar a ela, o WhatsApp recarrega (alguns segundos), sem novo login.
- Notificações só chegam das contas que estão carregadas. Contas descarregadas só voltam a notificar quando você as abre de novo.

## Requisitos

- [Node.js](https://nodejs.org/) 22 ou superior, com npm.
- [Rust](https://www.rust-lang.org/tools/install) (toolchain estável, com `cargo`).
- Dependências do Tauri 2 para o seu sistema operacional. Veja a [documentação do Tauri](https://v2.tauri.app/start/prerequisites/).

### Linux (Fedora)

Além do Rust e do Node, instale as bibliotecas de desenvolvimento do WebKitGTK:

```bash
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel
sudo dnf group install -y c-development
```

### Windows

- **Microsoft C++ Build Tools** (carga de trabalho "Desenvolvimento para desktop com C++").
- **Microsoft Edge WebView2 Runtime**. Já vem instalado no Windows 10 (atualizado) e no Windows 11.
- Rust instalado pelo `rustup` com o target MSVC (padrão no Windows).

## Rodar em desenvolvimento

```bash
npm install
npm run tauri dev
```

Na primeira execução o Rust compila todas as dependências, o que demora alguns minutos.

## Gerar instaladores

### Linux

```bash
npm install
npm run tauri build -- --bundles rpm,appimage
```

Saída em `src-tauri/target/release/bundle/`:

- `rpm/Multi WhatsApp-0.1.0-1.x86_64.rpm` (instalar com `sudo dnf install ./arquivo.rpm`)
- `appimage/Multi WhatsApp_0.1.0_amd64.AppImage` (executável, sem instalação)

### Windows

```powershell
npm install
npm run tauri build -- --bundles nsis,msi
```

Saída em `src-tauri\target\release\bundle\`:

- `nsis\Multi WhatsApp_0.1.0_x64-setup.exe`
- `msi\Multi WhatsApp_0.1.0_x64_en-US.msi`

Também é possível gerar o build pelo GitHub Actions: o workflow `.github/workflows/windows.yml` roda em `windows-latest` e publica os instaladores como artefato chamado `multi-whats-windows`. Ele roda manualmente (aba **Actions** → **Build Windows** → **Run workflow**) e em cada pull request.

## Onde ficam os dados

Os dados de cada conta ficam em uma subpasta `contas/<número>` dentro da pasta de dados do app:

- **Linux:** `~/.local/share/dev.rafael.multiwhats/contas/`
- **Windows:** `%APPDATA%\dev.rafael.multiwhats\contas\`

Apagar essa pasta desconecta todas as contas e exige novo login por QR code.

## Limitações conhecidas

- Não há testes automatizados.
- A versão do Windows ainda não foi testada num Windows real. Confirme a instalação e a troca de contas antes de distribuir.
- Os instaladores não são assinados digitalmente, então o Windows SmartScreen pode mostrar um aviso na primeira execução.
- O app usa o WhatsApp Web oficial. Ele depende do funcionamento e dos termos de uso do próprio WhatsApp.
