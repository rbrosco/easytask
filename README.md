# EasyTask

Aplicação desktop em **Rust + TypeScript (Tauri v2)** inspirada no **Windows 11 Task Manager**, reunindo diagnóstico avançado de hardware, monitoramento completo de rede, radar de Inteligência Artificial, controle RGB, gerenciamento de serviços, usuários, discos e agendamentos — empacotada como **AppImage** para Linux.

## Recursos

- **Processos & Controle de Travados**: tabela estilo Windows Task Manager com mapa de calor, detecção automática de processos travados/zumbis/congelados (`D`, `Z`, `T`), **Fechar Travados**, `SIGTERM`, `SIGKILL (-9)`, matar árvore de processos, congelar/retomar e ajuste de prioridade (`nice`).
- **Desempenho em Tempo Real**: gráficos ao vivo (janela de 60s) para CPU (geral e por núcleo lógico), Memória/Cache/Swap, cada disco físico separado, Rede (RX/TX) e GPU.
- **Visão de Discos Separada**: IOPS de leitura e escrita, taxa em MB/s, tempo ativo (`%`), fila de I/O, temperatura, scheduler, status SMART, partições montadas com abertura rápida no gerenciador de arquivos, Top processos em I/O e `sync`.
- **Lançador, Inicialização & Agendamentos**:
  - Botão **+ Nova Tarefa** (com suporte a privilégios via `pkexec`).
  - Catálogo de aplicativos instalados (`.desktop`).
  - Gerenciador de aplicativos de inicialização (**XDG Autostart**).
  - Agendador de tarefas (**Crontab** com presets rápidos + visualização de **Systemd Timers**).
- **CPU**: especificações completas do processador, família/modelo/stepping/microcode, clocks em tempo real por núcleo, hierarquia de cache L1/L2/L3, conjuntos de instruções (`AVX2`, `AES-NI`, `FMA3`, etc.) e Placa-Mãe/BIOS (SMBIOS/DMI).
- **GPU**: suporte multi-GPU (NVIDIA via `nvidia-smi`, AMD via `sysfs`/`ROCm`, Intel via `DRM`/`i915`), VRAM, clocks, temperatura, TDP, driver, PCIe, APIs compute e saídas HDMI/DP conectadas.
- **Sensores**: sensores `hwmon`/ACPI (temperaturas, ventoinhas RPM, tensões, potência, baterias), armazenamento, árvore PCIe/USB, resumo do sistema, **Benchmark CPU/Memória nativo em Rust** e **Teste de Stress & Estabilidade**.
- **Monitoramento Completo de Rede**: tráfego RX/TX ao vivo, interfaces (IPv4/IPv6, MAC, MTU, link Mbps, Wi-Fi SSID/dBm), conexões TCP/UDP e portas em escuta mapeadas ao PID/processo (`ss -tunap`), DNS, rotas/gateway, **Ping/Latência** e **Verificador de Porta TCP + DNS**.
- **Radar de IA**: detecta se há Inteligência Artificial rodando no sistema (Ollama + modelos locais via API, `llama.cpp`, vLLM, LM Studio, ComfyUI, Stable Diffusion, PyTorch, TensorFlow, agentes/IDEs de IA), portas de APIs de IA e aceleradores de hardware (CUDA, ROCm, NPU, Vulkan/OpenVINO, CPU AVX/VNNI).
- **Controle RGB**: integração com **OpenRGB** (SDK Server + CLI) e **LEDs `sysfs`** do Kernel Linux, com prévia animada, paleta de cores, brilho e modos (Estático, Respiração, Arco-Íris, Térmico CPU e Apagado).
- **Serviços (`systemd`)**: listar, iniciar, parar, reiniciar, habilitar/desabilitar serviços do sistema e do usuário (`--user`) e visualizar logs (`journalctl`).
- **Usuários & Sessões**: sessões ativas (`loginctl`), consumo agregado de CPU/RAM/processos/IA por usuário e opção para desconectar sessões.
- **5 Temas Integrados**: Fluent Escuro (Win11), Fluent Claro (Win11), OLED Preto Puro, ROG Crimson Gaming e Nordic Frost.

## Download / Instalação (Linux & Windows)

Todos os pacotes prontos estão disponíveis na aba **[Releases](https://github.com/rbrosco/easytask/releases)**:

### Linux
- **AppImage**: `EasyTask_*_amd64.AppImage`
  ```bash
  chmod +x EasyTask_*_amd64.AppImage
  ./EasyTask_*_amd64.AppImage
  ```
  *(Sem FUSE v2: `APPIMAGE_EXTRACT_AND_RUN=1 ./EasyTask_*_amd64.AppImage`)*
- **Pacote Portátil `.tar.gz`**: `EasyTask_*_linux_x64.tar.gz`
  ```bash
  tar -xzf EasyTask_*_linux_x64.tar.gz
  ./easytask-*-linux-x64/easytask
  ```
- **Debian / Ubuntu**: `EasyTask_*_amd64.deb`
- **Fedora / openSUSE / RHEL**: `EasyTask-*.x86_64.rpm`

### Windows (10 / 11 x64)
- **Instalador `.exe`**: `EasyTask_*_x64-setup.exe`
- **Instalador `.msi`**: `EasyTask_*_x64_en-US.msi`
- **Portátil `.zip` / `.tar.gz`**: `EasyTask_*_windows_x64_portable.zip` (extraia e execute `EasyTask.exe`)

## Desenvolvimento & Build Local

Requisitos no Linux: Rust (`cargo`), Node.js + `pnpm`, e dependências GTK3 / WebKit2GTK 4.1 (`webkit2gtk-4.1`, `gtk3`, `librsvg`).

```bash
pnpm install
pnpm tauri dev
pnpm build:appimage
```
