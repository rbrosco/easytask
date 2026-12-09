#[derive(Debug, Clone)]
pub struct ServiceClassification {
    pub display_name: String,
    pub summary: String,
    pub category: String,
    pub category_label: String,
    pub status_label: String,
    pub boot_label: String,
    pub is_installed: bool,
}

pub fn service_category_label(cat: &str) -> &'static str {
    match cat {
        "ai" => "Inteligência Artificial",
        "containers" => "Containers & Bancos",
        "network" => "Rede & Remoto",
        "audio_video" => "Áudio, Vídeo & Jogos",
        "desktop" => "Área de Trabalho & Apps",
        "hardware" => "Hardware, Energia & Impressão",
        "security" => "Segurança & Chaves",
        "system" => "Sistema & Manutenção",
        "boot" => "Inicialização (Boot & Kernel)",
        _ => "Sistema & Manutenção",
    }
}

pub fn translate_status(load_state: &str, active_state: &str, sub_state: &str) -> String {
    if load_state == "not-found" {
        return "Não Instalado".to_string();
    }
    if load_state == "masked" {
        return "Bloqueado".to_string();
    }
    match (active_state, sub_state) {
        ("active", "running") => "Em Execução".to_string(),
        ("active", "exited") => "Ativo (Concluído)".to_string(),
        ("active", "waiting") => "Aguardando".to_string(),
        ("active", _) => "Ativo".to_string(),
        ("failed", _) => "Com Falha".to_string(),
        ("activating", _) => "Iniciando...".to_string(),
        ("deactivating", _) => "Parando...".to_string(),
        ("reloading", _) => "Recarregando...".to_string(),
        ("inactive", "dead") | ("inactive", "stopped") => "Parado".to_string(),
        ("inactive", _) => "Inativo".to_string(),
        _ => active_state.to_string(),
    }
}

pub fn translate_boot(enabled_state: &str) -> String {
    match enabled_state {
        "enabled" | "enabled-runtime" => "Inicia no Boot".to_string(),
        "disabled" => "Desabilitado".to_string(),
        "static" => "Sob Demanda".to_string(),
        "indirect" => "Indireto".to_string(),
        "generated" => "Gerado pelo Sistema".to_string(),
        "transient" => "Temporário (Sessão)".to_string(),
        "masked" | "masked-runtime" => "Bloqueado (Masked)".to_string(),
        "alias" => "Atalho (Alias)".to_string(),
        "manual" => "Manual".to_string(),
        other => other.to_string(),
    }
}

struct KnownService {
    key: &'static str,
    display_name: &'static str,
    summary: &'static str,
    category: &'static str,
}

const KNOWN_SERVICES: &[KnownService] = &[
    // --- Inteligência Artificial ---
    KnownService { key: "ollama", display_name: "Ollama (Servidor de IA Local)", summary: "Executa modelos de linguagem (LLMs) localmente via API", category: "ai" },
    KnownService { key: "llama-server", display_name: "llama.cpp Server (IA Local)", summary: "Servidor de inferência local para modelos GGUF", category: "ai" },
    KnownService { key: "vllm", display_name: "vLLM (Servidor LLM)", summary: "Motor de inferência de alta vazão para modelos de IA", category: "ai" },
    KnownService { key: "local-ai", display_name: "LocalAI", summary: "API compatível com OpenAI executada localmente", category: "ai" },
    KnownService { key: "open-webui", display_name: "Open WebUI (Interface IA)", summary: "Interface web para conversar com modelos de IA locais", category: "ai" },
    KnownService { key: "comfyui", display_name: "ComfyUI (Geração de Imagens IA)", summary: "Servidor de geração de imagens e vídeos com IA", category: "ai" },
    KnownService { key: "voxtype", display_name: "Voxtype (Ditado por Voz IA)", summary: "Serviço de reconhecimento de fala e ditado offline", category: "ai" },

    // --- Containers, Bancos & Servidores ---
    KnownService { key: "docker", display_name: "Docker Engine", summary: "Executa e gerencia containers de aplicativos Docker", category: "containers" },
    KnownService { key: "containerd", display_name: "Containerd Runtime", summary: "Motor de baixo nível que roda containers OCI/Docker", category: "containers" },
    KnownService { key: "podman", display_name: "Podman (Containers)", summary: "Gerenciador de containers compatível com Docker", category: "containers" },
    KnownService { key: "podman-restart", display_name: "Podman (Reinício Automático)", summary: "Reinicia containers Podman configurados para iniciar no boot", category: "containers" },
    KnownService { key: "postgresql", display_name: "PostgreSQL (Banco de Dados)", summary: "Servidor de banco de dados relacional PostgreSQL", category: "containers" },
    KnownService { key: "mariadb", display_name: "MariaDB (Banco de Dados)", summary: "Servidor de banco de dados relacional MariaDB", category: "containers" },
    KnownService { key: "mysql", display_name: "MySQL (Banco de Dados)", summary: "Servidor de banco de dados relacional MySQL", category: "containers" },
    KnownService { key: "mysqld", display_name: "MySQL Server", summary: "Servidor de banco de dados relacional MySQL", category: "containers" },
    KnownService { key: "redis", display_name: "Redis (Cache / Banco em Memória)", summary: "Banco de dados ultrarrápido em memória chave-valor", category: "containers" },
    KnownService { key: "valkey", display_name: "Valkey (Cache em Memória)", summary: "Servidor de cache e banco em memória compatível com Redis", category: "containers" },
    KnownService { key: "mongodb", display_name: "MongoDB (Banco NoSQL)", summary: "Servidor de banco de dados NoSQL orientado a documentos", category: "containers" },
    KnownService { key: "mongod", display_name: "MongoDB (Banco NoSQL)", summary: "Servidor de banco de dados NoSQL orientado a documentos", category: "containers" },
    KnownService { key: "nginx", display_name: "Nginx (Servidor Web)", summary: "Servidor HTTP de alta performance e proxy reverso", category: "containers" },
    KnownService { key: "httpd", display_name: "Apache HTTP (Servidor Web)", summary: "Servidor web Apache para hospedar sites e APIs", category: "containers" },
    KnownService { key: "apache2", display_name: "Apache HTTP (Servidor Web)", summary: "Servidor web Apache para hospedar sites e APIs", category: "containers" },
    KnownService { key: "caddy", display_name: "Caddy (Servidor Web)", summary: "Servidor web moderno com HTTPS automático", category: "containers" },
    KnownService { key: "libvirtd", display_name: "Libvirt (Máquinas Virtuais)", summary: "Gerencia VMs KVM/QEMU no sistema", category: "containers" },
    KnownService { key: "virtqemud", display_name: "QEMU/KVM Virtualização", summary: "Daemon modular para máquinas virtuais QEMU", category: "containers" },
    KnownService { key: "supervisord", display_name: "Supervisor (Gerenciador de Processos)", summary: "Mantém processos e serviços customizados sempre ativos", category: "containers" },

    // --- Rede, VPN & Acesso Remoto ---
    KnownService { key: "networkmanager", display_name: "NetworkManager (Rede Principal)", summary: "Controla conexões de cabo Ethernet, Wi-Fi e VPN", category: "network" },
    KnownService { key: "networkmanager-wait-online", display_name: "Aguardar Rede no Boot", summary: "Aguarda a internet ficar online durante a inicialização", category: "network" },
    KnownService { key: "networkmanager-dispatcher", display_name: "Eventos de Rede (Dispatcher)", summary: "Executa scripts automáticos ao conectar/desconectar redes", category: "network" },
    KnownService { key: "wpa_supplicant", display_name: "WPA Supplicant (Wi-Fi)", summary: "Autenticação e criptografia de redes Wi-Fi (WPA2/WPA3)", category: "network" },
    KnownService { key: "iwd", display_name: "iNet Wireless (Wi-Fi)", summary: "Serviço moderno de conexão Wi-Fi Linux", category: "network" },
    KnownService { key: "systemd-networkd", display_name: "Systemd Network (Rede)", summary: "Configurador nativo de interfaces de rede do systemd", category: "network" },
    KnownService { key: "systemd-resolved", display_name: "Resolução DNS (Systemd)", summary: "Traduz endereços de sites (DNS) com cache local", category: "network" },
    KnownService { key: "sshd", display_name: "OpenSSH Server (Acesso Remoto)", summary: "Permite acesso remoto seguro por terminal via SSH", category: "network" },
    KnownService { key: "ssh", display_name: "OpenSSH Server (Acesso Remoto)", summary: "Permite acesso remoto seguro por terminal via SSH", category: "network" },
    KnownService { key: "tailscaled", display_name: "Tailscale VPN", summary: "Rede privada virtual segura (Mesh WireGuard)", category: "network" },
    KnownService { key: "anydesk", display_name: "AnyDesk (Acesso Remoto)", summary: "Serviço de controle remoto de área de trabalho AnyDesk", category: "network" },
    KnownService { key: "rustdesk", display_name: "RustDesk (Acesso Remoto)", summary: "Serviço open-source de área de trabalho remota", category: "network" },
    KnownService { key: "teamviewerd", display_name: "TeamViewer (Acesso Remoto)", summary: "Serviço de acesso remoto TeamViewer", category: "network" },
    KnownService { key: "modemmanager", display_name: "ModemManager (Rede Móvel)", summary: "Gerencia modems 4G/5G e dispositivos banda larga móvel", category: "network" },
    KnownService { key: "avahi-daemon", display_name: "Avahi (Descoberta na Rede Local)", summary: "Localiza impressoras e computadores na rede local (.local)", category: "network" },
    KnownService { key: "bluetooth", display_name: "Bluetooth (BlueZ)", summary: "Gerencia fones, teclados, mouses e controles Bluetooth", category: "network" },
    KnownService { key: "obex", display_name: "Bluetooth OBEX (Transferência)", summary: "Permite enviar e receber arquivos via Bluetooth", category: "network" },
    KnownService { key: "chronyd", display_name: "Chrony (Relógio da Internet NTP)", summary: "Mantém a data e hora do PC sincronizadas com precisão", category: "network" },
    KnownService { key: "systemd-timesyncd", display_name: "Sincronização de Relógio (NTP)", summary: "Ajusta automaticamente data e hora pela internet", category: "network" },
    KnownService { key: "firewalld", display_name: "Firewalld (Firewall)", summary: "Protege o computador filtrando conexões de rede", category: "network" },
    KnownService { key: "ufw", display_name: "UFW (Firewall Simplificado)", summary: "Gerenciador de regras de firewall de entrada/saída", category: "network" },
    KnownService { key: "nftables", display_name: "NFTables (Firewall Kernel)", summary: "Regras de filtragem de pacotes de rede no kernel", category: "network" },
    KnownService { key: "iptables", display_name: "IPTables (Firewall Kernel)", summary: "Regras clássicas de firewall de rede Linux", category: "network" },
    KnownService { key: "dnsmasq", display_name: "Dnsmasq (DNS & DHCP Local)", summary: "Servidor leve de cache DNS e distribuição de IPs", category: "network" },
    KnownService { key: "smb", display_name: "Samba (Compartilhamento de Rede)", summary: "Compartilha pastas na rede local (compatível com Windows)", category: "network" },
    KnownService { key: "smbd", display_name: "Samba (Compartilhamento de Rede)", summary: "Compartilha pastas na rede local (compatível com Windows)", category: "network" },
    KnownService { key: "nmb", display_name: "Samba NetBIOS", summary: "Anuncia o nome do computador na rede Windows/Samba", category: "network" },
    KnownService { key: "syncthing", display_name: "Syncthing (Sincronização P2P)", summary: "Sincroniza pastas automaticamente entre dispositivos", category: "network" },
    KnownService { key: "autofs", display_name: "AutoFS (Montagem Automática)", summary: "Monta compartilhamentos de rede e discos sob demanda", category: "network" },

    // --- Áudio, Vídeo & Jogos ---
    KnownService { key: "pipewire", display_name: "PipeWire (Servidor de Áudio e Vídeo)", summary: "Controla som, microfones, webcams e compartilhamento de tela", category: "audio_video" },
    KnownService { key: "pipewire-pulse", display_name: "PipeWire (Compatibilidade PulseAudio)", summary: "Permite que apps PulseAudio reproduzam som pelo PipeWire", category: "audio_video" },
    KnownService { key: "pipewire-media-session", display_name: "PipeWire Media Session", summary: "Gerenciador legado de roteamento de áudio PipeWire", category: "audio_video" },
    KnownService { key: "wireplumber", display_name: "WirePlumber (Gerenciador de Áudio)", summary: "Gerencia dispositivos de som, volume e perfis Bluetooth no PipeWire", category: "audio_video" },
    KnownService { key: "pulseaudio", display_name: "PulseAudio (Servidor de Som)", summary: "Servidor de áudio tradicional do Linux", category: "audio_video" },
    KnownService { key: "alsa-restore", display_name: "ALSA (Restaurar Volume)", summary: "Restaura os níveis de volume da placa de som ao ligar", category: "audio_video" },
    KnownService { key: "alsa-state", display_name: "ALSA (Estado da Placa de Som)", summary: "Salva e gerencia configurações da placa de som ALSA", category: "audio_video" },
    KnownService { key: "gamemoded", display_name: "GameMode (Otimização de Jogos)", summary: "Ativa modo de alto desempenho da CPU/GPU ao abrir jogos", category: "audio_video" },
    KnownService { key: "rtkit-daemon", display_name: "RTKit (Áudio sem Travamentos)", summary: "Dá prioridade em tempo real para o som não engasgar", category: "audio_video" },
    KnownService { key: "sunshine", display_name: "Sunshine (Streaming de Jogos)", summary: "Transmite jogos do PC para outros dispositivos (Moonlight)", category: "audio_video" },

    // --- Área de Trabalho & Apps ---
    KnownService { key: "sddm", display_name: "SDDM (Tela de Login)", summary: "Gerenciador da tela de login gráfica (KDE/Wayland/X11)", category: "desktop" },
    KnownService { key: "gdm", display_name: "GDM (Tela de Login GNOME)", summary: "Gerenciador da tela de login do GNOME", category: "desktop" },
    KnownService { key: "lightdm", display_name: "LightDM (Tela de Login)", summary: "Gerenciador leve da tela de login gráfica", category: "desktop" },
    KnownService { key: "niri", display_name: "Niri (Compositor Wayland)", summary: "Gerenciador de janelas rolável do ambiente gráfico", category: "desktop" },
    KnownService { key: "hyprland", display_name: "Hyprland (Compositor Wayland)", summary: "Compositor Wayland dinâmico com animações", category: "desktop" },
    KnownService { key: "mako", display_name: "Mako (Notificações Wayland)", summary: "Exibe notificações pop-up na área de trabalho Wayland", category: "desktop" },
    KnownService { key: "dunst", display_name: "Dunst (Notificações)", summary: "Exibe notificações leves na área de trabalho", category: "desktop" },
    KnownService { key: "swaync", display_name: "SwayNC (Central de Notificações)", summary: "Painel e histórico de notificações Wayland", category: "desktop" },
    KnownService { key: "waybar", display_name: "Waybar (Barra Superior)", summary: "Barra de status e indicadores do ambiente Wayland", category: "desktop" },
    KnownService { key: "noctalia", display_name: "Noctalia (Desktop Shell)", summary: "Interface de barra e widgets da área de trabalho", category: "desktop" },
    KnownService { key: "waywallen", display_name: "Waywallen (Papel de Parede)", summary: "Gerencia papéis de parede animados/dinâmicos no Wayland", category: "desktop" },
    KnownService { key: "dconf", display_name: "DConf (Preferências do Usuário)", summary: "Banco de configurações de temas e aplicativos GTK/GNOME", category: "desktop" },
    KnownService { key: "at-spi-dbus-bus", display_name: "Acessibilidade (AT-SPI)", summary: "Suporte a leitores de tela e recursos de acessibilidade", category: "desktop" },
    KnownService { key: "gvfs-daemon", display_name: "GVFS (Arquivos Virtuais)", summary: "Permite abrir lixeira, pendrives e pastas de rede nos apps", category: "desktop" },
    KnownService { key: "gvfs-metadata", display_name: "GVFS Metadados", summary: "Guarda ícones, posições e informações extras de arquivos", category: "desktop" },
    KnownService { key: "xdg-document-portal", display_name: "Portal XDG (Documentos)", summary: "Media acesso seguro a arquivos para apps Flatpak/sandbox", category: "desktop" },
    KnownService { key: "xdg-permission-store", display_name: "Portal XDG (Permissões)", summary: "Armazena permissões de câmera, microfone e arquivos dos apps", category: "desktop" },
    KnownService { key: "kde-material-you-colors", display_name: "KDE Material You (Cores)", summary: "Gera paleta de cores automática a partir do papel de parede", category: "desktop" },
    KnownService { key: "plasma-kactivitymanagerd", display_name: "KDE Atividades", summary: "Rastreia aplicativos e documentos recentes no KDE Plasma", category: "desktop" },
    KnownService { key: "plasma-kded6", display_name: "KDE Daemon de Serviços (KDED6)", summary: "Executa módulos de fundo do ambiente KDE Plasma 6", category: "desktop" },
    KnownService { key: "plasma-kwin_wayland", display_name: "KWin Wayland (Janelas KDE)", summary: "Compositor e gerenciador de janelas do KDE Plasma", category: "desktop" },
    KnownService { key: "plasma-plasmashell", display_name: "KDE Plasma Shell", summary: "Painel, menu iniciar e widgets da área de trabalho KDE", category: "desktop" },
    KnownService { key: "plasma-powerdevil", display_name: "KDE PowerDevil (Energia)", summary: "Controla brilho da tela, suspensão e bateria no KDE", category: "desktop" },
    KnownService { key: "plasma-polkit-agent", display_name: "Polkit KDE (Janela de Senha)", summary: "Exibe pedidos de senha administrativa no KDE", category: "desktop" },
    KnownService { key: "plasma-xdg-desktop-portal-kde", display_name: "Portal XDG (KDE)", summary: "Fornece diálogos nativos de arquivos e captura de tela KDE", category: "desktop" },
    KnownService { key: "xdg-desktop-portal", display_name: "Portal de Desktop XDG", summary: "Integra apps com temas, seletor de arquivos e captura de tela", category: "desktop" },
    KnownService { key: "xdg-desktop-portal-gnome", display_name: "Portal XDG (GNOME)", summary: "Implementação GNOME para diálogos e captura de tela", category: "desktop" },
    KnownService { key: "xdg-desktop-portal-gtk", display_name: "Portal XDG (GTK)", summary: "Implementação GTK para temas e seletores de arquivo", category: "desktop" },
    KnownService { key: "xdg-desktop-portal-hyprland", display_name: "Portal XDG (Hyprland)", summary: "Compartilhamento de tela e diálogos no Hyprland", category: "desktop" },

    // --- Hardware, Energia, Discos & Impressão ---
    KnownService { key: "cups", display_name: "CUPS (Servidor de Impressão)", summary: "Gerencia impressoras locais, de rede e filas de impressão", category: "hardware" },
    KnownService { key: "cups-browsed", display_name: "CUPS Descoberta de Impressoras", summary: "Encontra automaticamente impressoras disponíveis no Wi-Fi", category: "hardware" },
    KnownService { key: "colord", display_name: "ColorD (Perfis de Cor)", summary: "Gerencia calibração de cores ICC de monitores e impressoras", category: "hardware" },
    KnownService { key: "udisks2", display_name: "UDisks2 (Montagem de Discos)", summary: "Monta automaticamente pendrives, HDs externos e partições", category: "hardware" },
    KnownService { key: "upower", display_name: "UPower (Bateria e Energia)", summary: "Monitora nível de bateria, carregador e consumo de energia", category: "hardware" },
    KnownService { key: "power-profiles-daemon", display_name: "Perfis de Energia", summary: "Alterna entre Economia, Balanceado e Alto Desempenho", category: "hardware" },
    KnownService { key: "thermald", display_name: "ThermalD (Controle Térmico)", summary: "Evita superaquecimento controlando temperatura da CPU", category: "hardware" },
    KnownService { key: "tlp", display_name: "TLP (Economia de Bateria)", summary: "Otimiza energia de notebooks Linux automaticamente", category: "hardware" },
    KnownService { key: "auto-cpufreq", display_name: "Auto-CPUFreq (Energia CPU)", summary: "Ajusta frequência e governador da CPU dinamicamente", category: "hardware" },
    KnownService { key: "lm_sensors", display_name: "LM Sensors (Sensores Hardware)", summary: "Inicializa leitura de temperaturas e ventoinhas da placa-mãe", category: "hardware" },
    KnownService { key: "smartd", display_name: "SMARTD (Saúde de SSD/HD)", summary: "Monitora saúde S.M.A.R.T. dos discos para prevenir falhas", category: "hardware" },
    KnownService { key: "fwupd", display_name: "FWUPD (Atualização de Firmware)", summary: "Atualiza BIOS/UEFI e firmware de periféricos com segurança", category: "hardware" },
    KnownService { key: "boltd", display_name: "Bolt (Dispositivos Thunderbolt)", summary: "Autoriza e gerencia docks e dispositivos Thunderbolt", category: "hardware" },
    KnownService { key: "openrgb", display_name: "OpenRGB (Iluminação LED)", summary: "Controla cores e efeitos de LEDs RGB do PC e periféricos", category: "hardware" },
    KnownService { key: "fstrim", display_name: "SSD TRIM (Otimização SSD)", summary: "Libera blocos não usados para manter a velocidade do SSD", category: "hardware" },
    KnownService { key: "lvm2-monitor", display_name: "LVM2 Monitor (Volumes)", summary: "Monitora snapshots e espelhamentos de volumes LVM", category: "hardware" },
    KnownService { key: "lvm2-lvmpolld", display_name: "LVM2 Poll Daemon", summary: "Acompanha operações longas em volumes lógicos LVM", category: "hardware" },
    KnownService { key: "dm-event", display_name: "Device-Mapper (Eventos Disco)", summary: "Monitora eventos de RAID, criptografia e volumes lógicos", category: "hardware" },
    KnownService { key: "accounts-daemon", display_name: "Contas de Usuário", summary: "Fornece informações de perfil, avatar e login de usuários", category: "hardware" },
    KnownService { key: "geoclue", display_name: "GeoClue (Localização)", summary: "Fornece geolocalização aproximada (fuso horário / luz noturna)", category: "hardware" },
    KnownService { key: "switcheroo-control", display_name: "Switcheroo (GPU Híbrida)", summary: "Alterna entre placa de vídeo integrada e dedicada", category: "hardware" },
    KnownService { key: "nvidia-persistenced", display_name: "NVIDIA Persistence Daemon", summary: "Mantém o driver NVIDIA carregado para resposta instantânea", category: "hardware" },
    KnownService { key: "nvidia-powerd", display_name: "NVIDIA Dynamic Boost", summary: "Gerencia potência dinâmica entre CPU e GPU NVIDIA", category: "hardware" },
    KnownService { key: "systemd-oomd", display_name: "Proteção contra Falta de RAM (OOM)", summary: "Previne congelamento total do PC quando a RAM enche", category: "hardware" },

    // --- Segurança, Chaves & Auditoria ---
    KnownService { key: "polkit", display_name: "Polkit (Permissões Admin)", summary: "Controla quais ações exigem senha de administrador", category: "security" },
    KnownService { key: "gnome-keyring-daemon", display_name: "GNOME Keyring (Cofre de Senhas)", summary: "Armazena senhas de Wi-Fi, apps e chaves SSH criptografadas", category: "security" },
    KnownService { key: "gpg-agent", display_name: "GnuPG Agent (Chaves PGP)", summary: "Mantém senhas de chaves criptográficas GPG em cache seguro", category: "security" },
    KnownService { key: "dirmngr", display_name: "GnuPG DirMngr (Certificados)", summary: "Baixa e valida chaves e certificados digitais na rede", category: "security" },
    KnownService { key: "keyboxd", display_name: "GnuPG Keybox (Banco de Chaves)", summary: "Gerencia o banco local de chaves públicas GPG", category: "security" },
    KnownService { key: "p11-kit-server", display_name: "P11-Kit (Certificados & SmartCard)", summary: "Compartilha certificados digitais e tokens PKCS#11", category: "security" },
    KnownService { key: "auditd", display_name: "AuditD (Auditoria de Segurança)", summary: "Registra eventos de segurança e acessos sensíveis do kernel", category: "security" },
    KnownService { key: "audit-rules", display_name: "Regras de Auditoria", summary: "Carrega regras de monitoramento de segurança no kernel", category: "security" },
    KnownService { key: "apparmor", display_name: "AppArmor (Isolamento de Apps)", summary: "Restringe permissões de aplicativos para maior segurança", category: "security" },
    KnownService { key: "fail2ban", display_name: "Fail2Ban (Proteção contra Invasão)", summary: "Bloqueia IPs após múltiplas tentativas falhas de login", category: "security" },
    KnownService { key: "archlinux-keyring-wkd-sync", display_name: "Chaves de Pacotes (Arch/Manjaro)", summary: "Atualiza assinaturas digitais dos repositórios de pacotes", category: "security" },

    // --- Sistema, Barramento & Manutenção ---
    KnownService { key: "dbus-broker", display_name: "D-Bus (Comunicação entre Apps)", summary: "Barramento central que permite aplicativos e serviços conversarem", category: "system" },
    KnownService { key: "dbus", display_name: "D-Bus (Comunicação entre Apps)", summary: "Barramento central de mensagens IPC do sistema", category: "system" },
    KnownService { key: "systemd-journald", display_name: "Systemd Journal (Logs do Sistema)", summary: "Coleta e armazena todos os logs de sistema e serviços", category: "system" },
    KnownService { key: "systemd-udevd", display_name: "Systemd Udev (Detecção Hardware)", summary: "Detecta dispositivos USB/PCI plugados e carrega drivers", category: "system" },
    KnownService { key: "systemd-logind", display_name: "Systemd Login (Sessões e Energia)", summary: "Gerencia sessões logadas, tampa do notebook e desligamento", category: "system" },
    KnownService { key: "systemd-machined", display_name: "Systemd Machines (VMs/Containers)", summary: "Registra containers e máquinas virtuais ativas no sistema", category: "system" },
    KnownService { key: "systemd-hostnamed", display_name: "Nome do Computador (Hostnamed)", summary: "Fornece e altera o hostname e modelo da máquina", category: "system" },
    KnownService { key: "systemd-localed", display_name: "Idioma e Teclado (Localed)", summary: "Gerencia idioma do sistema e layout do teclado", category: "system" },
    KnownService { key: "systemd-timedated", display_name: "Data, Hora e Fuso (Timedated)", summary: "Controla relógio do sistema e fuso horário", category: "system" },
    KnownService { key: "cronie", display_name: "Cron (Agendador de Tarefas)", summary: "Executa scripts e tarefas agendadas automaticamente", category: "system" },
    KnownService { key: "cron", display_name: "Cron (Agendador de Tarefas)", summary: "Executa scripts e tarefas agendadas automaticamente", category: "system" },
    KnownService { key: "crond", display_name: "Cron (Agendador de Tarefas)", summary: "Executa scripts e tarefas agendadas automaticamente", category: "system" },
    KnownService { key: "logrotate", display_name: "Rotação de Logs (Logrotate)", summary: "Compacta e limpa arquivos de log antigos para economizar disco", category: "system" },
    KnownService { key: "man-db", display_name: "Índice de Manuais (man-db)", summary: "Atualiza o banco de busca das páginas de ajuda do terminal", category: "system" },
    KnownService { key: "pamac-daemon", display_name: "Pamac (Gerenciador de Pacotes)", summary: "Instala e atualiza programas e pacotes no Manjaro", category: "system" },
    KnownService { key: "pamac-cleancache", display_name: "Pamac (Limpeza de Cache)", summary: "Remove pacotes antigos em cache para liberar espaço", category: "system" },
    KnownService { key: "snapd", display_name: "Snapd (Pacotes Snap)", summary: "Gerencia instalação e execução de aplicativos Snap", category: "system" },
    KnownService { key: "flatpak-system-helper", display_name: "Flatpak (Helper do Sistema)", summary: "Auxilia na instalação de aplicativos Flatpak", category: "system" },
    KnownService { key: "shadow", display_name: "Verificação de Contas (Shadow)", summary: "Verifica integridade dos arquivos de usuários e senhas", category: "system" },
    KnownService { key: "systemd-coredump", display_name: "Systemd CoreDump (Relatórios Crash)", summary: "Salva diagnósticos quando algum programa fecha inesperadamente", category: "system" },
    KnownService { key: "systemd-tmpfiles-clean", display_name: "Limpeza de Arquivos Temporários", summary: "Remove arquivos temporários expirados (/tmp, /var/tmp)", category: "system" },
    KnownService { key: "systemd-tmpfiles-setup", display_name: "Pastas Temporárias do Sistema", summary: "Cria diretórios e permissões temporárias necessárias aos serviços", category: "system" },
    KnownService { key: "systemd-tmpfiles-setup-dev", display_name: "Dispositivos Temporários (/dev)", summary: "Prepara nós de dispositivos estáticos em /dev", category: "system" },
    KnownService { key: "systemd-tmpfiles-setup-dev-early", display_name: "Dispositivos Iniciais (/dev)", summary: "Prepara nós básicos de dispositivos no início do boot", category: "system" },

    // --- Boot & Kernel ---
    KnownService { key: "kmod-static-nodes", display_name: "Nós Estáticos do Kernel", summary: "Lista nós de dispositivos exigidos pelos módulos do kernel", category: "boot" },
    KnownService { key: "ldconfig", display_name: "Cache de Bibliotecas (ldconfig)", summary: "Atualiza o índice de bibliotecas compartilhadas (.so)", category: "boot" },
    KnownService { key: "emergency", display_name: "Shell de Emergência", summary: "Terminal mínimo usado para recuperação em falhas graves de boot", category: "boot" },
    KnownService { key: "rescue", display_name: "Modo de Recuperação (Rescue)", summary: "Modo de manutenção monousuário para reparo do sistema", category: "boot" },
    KnownService { key: "mkinitcpio-generate-shutdown-ramfs", display_name: "Imagem de Desligamento (RamFS)", summary: "Prepara ambiente seguro para desmontar discos ao desligar", category: "boot" },
    KnownService { key: "dracut-shutdown", display_name: "Dracut (Desligamento Seguro)", summary: "Prepara desmontagem limpa do sistema de arquivos ao desligar", category: "boot" },
    KnownService { key: "systemd-modules-load", display_name: "Carregamento de Módulos Kernel", summary: "Carrega drivers e módulos configurados na inicialização", category: "boot" },
    KnownService { key: "systemd-sysctl", display_name: "Parâmetros do Kernel (sysctl)", summary: "Aplica ajustes de rede, memória e segurança do kernel", category: "boot" },
    KnownService { key: "systemd-random-seed", display_name: "Entropia Criptográfica", summary: "Salva e restaura semente aleatória para criptografia segura", category: "boot" },
    KnownService { key: "systemd-remount-fs", display_name: "Montagem do Sistema Raiz", summary: "Aplica opções de montagem de leitura/escrita nas partições", category: "boot" },
    KnownService { key: "systemd-udev-trigger", display_name: "Detecção Inicial de Hardware", summary: "Dispara reconhecimento de todos os dispositivos ao ligar o PC", category: "boot" },
    KnownService { key: "systemd-user-sessions", display_name: "Liberação de Logins", summary: "Permite que usuários façam login após o boot concluir", category: "boot" },
    KnownService { key: "systemd-vconsole-setup", display_name: "Fonte e Teclado do Console", summary: "Configura layout ABNT2/teclado nos terminais TTY", category: "boot" },
    KnownService { key: "systemd-update-utmp", display_name: "Registro de Boot/Login (UTMP)", summary: "Registra horário de inicialização e status do sistema", category: "boot" },
    KnownService { key: "systemd-journal-flush", display_name: "Persistência de Logs no Disco", summary: "Move os logs iniciais do boot da RAM para o disco", category: "boot" },

    // --- Windows Well-Known Services ---
    KnownService { key: "windefend", display_name: "Windows Defender Antivírus", summary: "Proteção em tempo real contra vírus e ameaças", category: "security" },
    KnownService { key: "mpssvc", display_name: "Firewall do Windows Defender", summary: "Filtra tráfego de rede e protege conexões do Windows", category: "security" },
    KnownService { key: "wuauserv", display_name: "Windows Update", summary: "Detecta, baixa e instala atualizações do Windows", category: "system" },
    KnownService { key: "spooler", display_name: "Spooler de Impressão", summary: "Gerencia fila de documentos enviados para impressoras", category: "hardware" },
    KnownService { key: "audiosrv", display_name: "Áudio do Windows", summary: "Controla reprodução e gravação de som no Windows", category: "audio_video" },
    KnownService { key: "audioendpointbuilder", display_name: "Dispositivos de Áudio Windows", summary: "Detecta fones, caixas de som e microfones", category: "audio_video" },
    KnownService { key: "dhcp", display_name: "Cliente DHCP (IP Automático)", summary: "Obtém endereço IP e DNS automaticamente do roteador", category: "network" },
    KnownService { key: "dnscache", display_name: "Cliente DNS (Cache)", summary: "Armazena em cache endereços de sites para navegação rápida", category: "network" },
    KnownService { key: "wlansvc", display_name: "Configuração Automática Wi-Fi", summary: "Gerencia conexões de rede sem fio no Windows", category: "network" },
    KnownService { key: "bthserv", display_name: "Suporte Bluetooth", summary: "Descoberta e pareamento de dispositivos Bluetooth", category: "network" },
    KnownService { key: "bits", display_name: "Transferência em Segundo Plano (BITS)", summary: "Baixa atualizações em segundo plano sem travar a rede", category: "system" },
    KnownService { key: "eventlog", display_name: "Log de Eventos do Windows", summary: "Registra logs de sistema, aplicativos e segurança", category: "system" },
    KnownService { key: "wsearch", display_name: "Windows Search (Indexação)", summary: "Indexa arquivos e e-mails para buscas rápidas", category: "desktop" },
    KnownService { key: "themes", display_name: "Temas do Windows", summary: "Gerencia aparência visual da área de trabalho", category: "desktop" },
    KnownService { key: "nvdisplay.containerlocalsystem", display_name: "NVIDIA Display Container", summary: "Serviço de painel e controle da placa de vídeo NVIDIA", category: "hardware" },
];

fn lookup_known_service(key: &str) -> Option<&'static KnownService> {
    let low = key.to_lowercase();
    KNOWN_SERVICES.iter().find(|s| s.key == low)
}

/// Decodes systemd hex escapes like `\x2d` -> `-` and `\x2e` -> `.`
pub fn unescape_systemd_name(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < bytes.len() {
        if i + 3 < bytes.len() && bytes[i] == b'\\' && bytes[i + 1] == b'x' {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 2..i + 4]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    if val.is_ascii_graphic() || val == b' ' {
                        out.push(val as char);
                        i += 4;
                        continue;
                    }
                }
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn humanize_service_slug(raw: &str) -> String {
    let cleaned = raw
        .trim()
        .trim_end_matches(".service")
        .trim_start_matches("org.kde.")
        .trim_start_matches("org.gnome.")
        .trim_start_matches("org.freedesktop.")
        .trim_start_matches("org.fedoraproject.")
        .trim_start_matches("com.")
        .trim_start_matches("io.");

    let words: Vec<String> = cleaned
        .split(['-', '_', '.'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let low = w.to_lowercase();
            match low.as_str() {
                "kde" => "KDE".to_string(),
                "gtk" => "GTK".to_string(),
                "gnome" => "GNOME".to_string(),
                "xdg" => "XDG".to_string(),
                "nm" => "NetworkManager".to_string(),
                "msm" => "Manjaro Settings".to_string(),
                "dbus" => "D-Bus".to_string(),
                "gpu" => "GPU".to_string(),
                "cpu" => "CPU".to_string(),
                "ssh" => "SSH".to_string(),
                "vpn" => "VPN".to_string(),
                "dns" => "DNS".to_string(),
                "ntp" => "NTP".to_string(),
                "cups" => "CUPS".to_string(),
                "lvm2" => "LVM2".to_string(),
                "gvfs" => "GVFS".to_string(),
                "gpg" => "GPG".to_string(),
                "ai" | "ia" => "IA".to_string(),
                "sn" => "StatusNotifier".to_string(),
                _ => {
                    let mut chars = w.chars();
                    match chars.next() {
                        Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
                        None => String::new(),
                    }
                }
            }
        })
        .collect();

    if words.is_empty() {
        raw.to_string()
    } else {
        words.join(" ")
    }
}

fn classify_known_app_autostart(slug: &str, raw_desc: &str) -> (String, String, &'static str) {
    let low = slug.to_lowercase();
    if low.contains("nm-applet") {
        return (
            "Ícone de Rede (NetworkManager)".to_string(),
            "Indicador de Wi-Fi e conexões na bandeja (início automático)".to_string(),
            "network",
        );
    }
    if low.contains("blueman") {
        return (
            "Blueman (Bandeja Bluetooth)".to_string(),
            "Ícone e gerenciador Bluetooth na bandeja (início automático)".to_string(),
            "network",
        );
    }
    if low.contains("remmina") {
        return (
            "Remmina (Bandeja Acesso Remoto)".to_string(),
            "Atalho de área de trabalho remota na bandeja (início automático)".to_string(),
            "network",
        );
    }
    if low.contains("kdeconnect") {
        return (
            "KDE Connect (Integração Celular)".to_string(),
            "Sincroniza notificações e arquivos com seu smartphone".to_string(),
            "desktop",
        );
    }
    if low.contains("pamac-tray") {
        return (
            "Pamac (Notificador de Atualizações)".to_string(),
            "Avisa na bandeja quando há atualizações de sistema/programas".to_string(),
            "desktop",
        );
    }
    if low.contains("msm_kde_notifier") || low.contains("msm-notifier") {
        return (
            "Manjaro Settings (Notificador)".to_string(),
            "Notifica sobre novos kernels e pacotes de idioma no Manjaro".to_string(),
            "desktop",
        );
    }
    if low.contains("print-applet") {
        return (
            "Monitor de Impressoras (Bandeja)".to_string(),
            "Mostra status e fila de impressão na bandeja do sistema".to_string(),
            "hardware",
        );
    }
    if low.contains("kup-daemon") {
        return (
            "Kup (Agendador de Backups)".to_string(),
            "Serviço automático de backup de arquivos do KDE".to_string(),
            "system",
        );
    }
    if low.contains("discover.notifier") {
        return (
            "Discover (Notificador de Apps KDE)".to_string(),
            "Verifica atualizações de aplicativos na loja KDE Discover".to_string(),
            "desktop",
        );
    }
    if low.contains("kitty") {
        return (
            "Kitty Terminal (Sessão App)".to_string(),
            "Instância do emulador de terminal Kitty gerenciada pelo systemd".to_string(),
            "desktop",
        );
    }
    if low.contains("fallback-session-restore") {
        return (
            "Restauração de Sessão KDE".to_string(),
            "Reabre aplicativos da sessão anterior do Plasma ao fazer login".to_string(),
            "desktop",
        );
    }
    if low.contains("xapp-sn-watcher") {
        return (
            "XApp Ícones de Bandeja".to_string(),
            "Suporte de compatibilidade para ícones na área de notificação".to_string(),
            "desktop",
        );
    }

    let pretty = if !raw_desc.is_empty()
        && !raw_desc.ends_with(".service")
        && !raw_desc.contains('@')
        && raw_desc.len() <= 55
    {
        raw_desc.to_string()
    } else {
        humanize_service_slug(slug)
    };
    (
        pretty,
        "Aplicativo ou componente de área de trabalho iniciado na sessão".to_string(),
        "desktop",
    )
}

fn kernel_module_hint(module: &str) -> &'static str {
    match module {
        "drm" => "Driver de vídeo / renderização gráfica (DRM)",
        "fuse" => "Suporte a sistemas de arquivos no espaço do usuário (FUSE / AppImage)",
        "dm_mod" => "Device-Mapper para criptografia de disco e volumes LVM",
        "configfs" => "Interface de configuração dinâmica do kernel (ConfigFS)",
        "efi_pstore" => "Armazenamento de logs de falhas críticas na UEFI",
        "loop" => "Montagem de imagens de disco (.iso / .img / Snap)",
        "nf_conntrack" => "Rastreamento de conexões de rede do firewall",
        "overlay" => "Sistema de arquivos em camadas (usado por Docker/Containers)",
        "br_netfilter" => "Filtragem de rede em pontes (usado por containers)",
        _ => "Carrega driver/módulo sob demanda no Kernel Linux",
    }
}

pub fn classify_service(
    unit_name: &str,
    load_state: &str,
    active_state: &str,
    sub_state: &str,
    enabled_state: &str,
    raw_description: &str,
) -> ServiceClassification {
    let is_installed = load_state != "not-found";
    let status_label = translate_status(load_state, active_state, sub_state);
    let boot_label = translate_boot(enabled_state);

    let decoded = unescape_systemd_name(unit_name);
    let base_no_ext = decoded.strip_suffix(".service").unwrap_or(&decoded);
    let base_l = base_no_ext.to_lowercase();

    // 1) Exact match in curated known services dictionary
    if let Some(known) = lookup_known_service(&base_l) {
        return ServiceClassification {
            display_name: known.display_name.to_string(),
            summary: known.summary.to_string(),
            category: known.category.to_string(),
            category_label: service_category_label(known.category).to_string(),
            status_label,
            boot_label,
            is_installed,
        };
    }

    // 2) Systemd autostart / transient desktop app units (`app-...`)
    if let Some(rest) = base_no_ext.strip_prefix("app-") {
        let app_slug = rest.split('@').next().unwrap_or(rest);
        let (title, summary, cat) = classify_known_app_autostart(app_slug, raw_description);
        return ServiceClassification {
            display_name: title,
            summary,
            category: cat.to_string(),
            category_label: service_category_label(cat).to_string(),
            status_label,
            boot_label,
            is_installed,
        };
    }

    // 3) D-Bus activated transient units (`dbus-:1.1-org.kde.kded6@0.service`)
    if base_l.starts_with("dbus-:") {
        let bus_part = base_no_ext
            .split('@')
            .next()
            .unwrap_or(base_no_ext);
        let clean_target = bus_part
            .split_once('-')
            .and_then(|(_, r)| r.split_once('-'))
            .map(|(_, target)| target)
            .unwrap_or(bus_part);
        let t_l = clean_target.to_lowercase();
        let (title, summary, cat) = if t_l.contains("kded") {
            (
                "KDE Daemon de Serviços (D-Bus)".to_string(),
                "Módulos em segundo plano do ambiente KDE ativados via D-Bus".to_string(),
                "desktop",
            )
        } else if t_l.contains("printing") {
            (
                "Configuração de Impressoras (D-Bus)".to_string(),
                "Serviço sob demanda para configurar impressoras no sistema".to_string(),
                "hardware",
            )
        } else if t_l.contains("atspi") {
            (
                "Registro de Acessibilidade AT-SPI (D-Bus)".to_string(),
                "Serviço de acessibilidade de interface ativado via D-Bus".to_string(),
                "desktop",
            )
        } else if t_l.contains("kwallet") {
            (
                "KDE Wallet — Cofre de Senhas (D-Bus)".to_string(),
                "Gerenciador de credenciais do KDE ativado sob demanda".to_string(),
                "security",
            )
        } else {
            (
                format!("{} (D-Bus)", humanize_service_slug(clean_target)),
                "Serviço de sessão ativado sob demanda pelo barramento D-Bus".to_string(),
                "desktop",
            )
        };
        return ServiceClassification {
            display_name: title,
            summary,
            category: cat.to_string(),
            category_label: service_category_label(cat).to_string(),
            status_label,
            boot_label,
            is_installed,
        };
    }

    // 4) Template units (`foo@bar.service`)
    if let Some((prefix, instance)) = base_no_ext.split_once('@') {
        let pref_l = prefix.to_lowercase();
        if pref_l == "modprobe" {
            return ServiceClassification {
                display_name: format!("Módulo do Kernel: {}", instance),
                summary: kernel_module_hint(instance).to_string(),
                category: "boot".to_string(),
                category_label: service_category_label("boot").to_string(),
                status_label,
                boot_label,
                is_installed,
            };
        }
        if pref_l == "getty" || pref_l == "autovt" {
            return ServiceClassification {
                display_name: format!("Terminal de Texto ({})", instance),
                summary: "Console de login em modo texto (Ctrl+Alt+F1..F6)".to_string(),
                category: "boot".to_string(),
                category_label: service_category_label("boot").to_string(),
                status_label,
                boot_label,
                is_installed,
            };
        }
        if pref_l == "user" {
            return ServiceClassification {
                display_name: format!("Gerenciador de Sessão (UID {})", instance),
                summary: "Instância do systemd que gerencia os serviços do usuário logado".to_string(),
                category: "system".to_string(),
                category_label: service_category_label("system").to_string(),
                status_label,
                boot_label,
                is_installed,
            };
        }
        if pref_l == "user-runtime-dir" {
            return ServiceClassification {
                display_name: format!("Diretório Runtime do Usuário (UID {})", instance),
                summary: "Cria e limpa a pasta temporária /run/user/<UID> da sessão".to_string(),
                category: "system".to_string(),
                category_label: service_category_label("system").to_string(),
                status_label,
                boot_label,
                is_installed,
            };
        }
        if pref_l == "systemd-backlight" {
            return ServiceClassification {
                display_name: "Brilho da Tela (Backlight)".to_string(),
                summary: "Salva e restaura o nível de brilho do monitor ao reiniciar".to_string(),
                category: "hardware".to_string(),
                category_label: service_category_label("hardware").to_string(),
                status_label,
                boot_label,
                is_installed,
            };
        }
        if pref_l == "systemd-fsck" {
            return ServiceClassification {
                display_name: "Verificação de Disco (fsck)".to_string(),
                summary: "Verifica a integridade do sistema de arquivos durante o boot".to_string(),
                category: "boot".to_string(),
                category_label: service_category_label("boot").to_string(),
                status_label,
                boot_label,
                is_installed,
            };
        }
        if pref_l == "openvpn-client" || pref_l == "openvpn-server" || pref_l == "wg-quick" {
            return ServiceClassification {
                display_name: format!("VPN {} ({})", humanize_service_slug(prefix), instance),
                summary: "Túnel de rede privada virtual configurado no sistema".to_string(),
                category: "network".to_string(),
                category_label: service_category_label("network").to_string(),
                status_label,
                boot_label,
                is_installed,
            };
        }
        if let Some(known) = lookup_known_service(&pref_l) {
            let inst_label = if instance.contains("pacman") {
                "Pacotes (Pacman)"
            } else {
                instance
            };
            return ServiceClassification {
                display_name: format!("{} ({})", known.display_name, inst_label),
                summary: known.summary.to_string(),
                category: known.category.to_string(),
                category_label: service_category_label(known.category).to_string(),
                status_label,
                boot_label,
                is_installed,
            };
        }
    }

    // 5) Prefix families (initrd-*, pm2-*, gvfs-*, plasma-*, xdg-desktop-portal-*, systemd-*)
    if base_l.starts_with("initrd-") {
        let part = humanize_service_slug(base_no_ext.trim_start_matches("initrd-"));
        return ServiceClassification {
            display_name: format!("Inicialização InitRD ({})", part),
            summary: "Etapa interna do boot inicial (ramdisk) antes de montar o sistema".to_string(),
            category: "boot".to_string(),
            category_label: service_category_label("boot").to_string(),
            status_label,
            boot_label,
            is_installed,
        };
    }

    if base_l.starts_with("pm2-") {
        let user = base_no_ext.trim_start_matches("pm2-");
        return ServiceClassification {
            display_name: format!("PM2 Node.js (Usuário {})", user),
            summary: "Gerenciador de processos Node.js em produção (início no boot)".to_string(),
            category: "containers".to_string(),
            category_label: service_category_label("containers").to_string(),
            status_label,
            boot_label,
            is_installed,
        };
    }

    if base_l.starts_with("gvfs-") {
        let part = humanize_service_slug(base_no_ext.trim_start_matches("gvfs-"));
        return ServiceClassification {
            display_name: format!("GVFS ({})", part),
            summary: "Serviço de montagem de volumes virtuais, celulares MTP ou rede".to_string(),
            category: "desktop".to_string(),
            category_label: service_category_label("desktop").to_string(),
            status_label,
            boot_label,
            is_installed,
        };
    }

    if base_l.starts_with("plasma-") || base_l.starts_with("kde-") {
        return ServiceClassification {
            display_name: format!("KDE {}", humanize_service_slug(base_no_ext)),
            summary: if !raw_description.is_empty() && raw_description != unit_name {
                raw_description.to_string()
            } else {
                "Componente da interface gráfica KDE Plasma".to_string()
            },
            category: "desktop".to_string(),
            category_label: service_category_label("desktop").to_string(),
            status_label,
            boot_label,
            is_installed,
        };
    }

    if base_l.starts_with("systemd-") {
        let cat = if base_l.contains("boot")
            || base_l.contains("fsck")
            || base_l.contains("udev")
            || base_l.contains("sysctl")
            || base_l.contains("modules")
            || base_l.contains("seed")
            || base_l.contains("remount")
            || base_l.contains("vconsole")
        {
            "boot"
        } else if base_l.contains("network") || base_l.contains("resolved") || base_l.contains("timesync") {
            "network"
        } else if base_l.contains("backlight") || base_l.contains("rfkill") || base_l.contains("oomd") {
            "hardware"
        } else {
            "system"
        };
        let part = humanize_service_slug(base_no_ext.trim_start_matches("systemd-"));
        let summary = if !raw_description.is_empty() && raw_description != unit_name {
            raw_description.to_string()
        } else {
            "Serviço nativo de infraestrutura do Systemd".to_string()
        };
        return ServiceClassification {
            display_name: format!("Systemd — {}", part),
            summary,
            category: cat.to_string(),
            category_label: service_category_label(cat).to_string(),
            status_label,
            boot_label,
            is_installed,
        };
    }

    // 6) Smart keyword-based fallback (works for both Linux & Windows!)
    let desc_l = raw_description.to_lowercase();
    let combined = format!("{} {}", base_l, desc_l);

    let cat = if combined.contains("ollama") || combined.contains("llm") || combined.contains("whisper") {
        "ai"
    } else if combined.contains("docker")
        || combined.contains("container")
        || combined.contains("postgres")
        || combined.contains("mysql")
        || combined.contains("maria")
        || combined.contains("redis")
        || combined.contains("mongo")
        || combined.contains("nginx")
        || combined.contains("apache")
        || combined.contains("sql")
    {
        "containers"
    } else if combined.contains("network")
        || combined.contains("wifi")
        || combined.contains("wlan")
        || combined.contains("vpn")
        || combined.contains("ssh")
        || combined.contains("bluetooth")
        || combined.contains("dns")
        || combined.contains("dhcp")
        || combined.contains("firewall")
        || combined.contains("remote")
        || combined.contains("http")
        || combined.contains("ntp")
    {
        "network"
    } else if combined.contains("audio")
        || combined.contains("sound")
        || combined.contains("pipewire")
        || combined.contains("pulse")
        || combined.contains("alsa")
        || combined.contains("game")
        || combined.contains("media")
    {
        "audio_video"
    } else if combined.contains("security")
        || combined.contains("defender")
        || combined.contains("antivirus")
        || combined.contains("keyring")
        || combined.contains("gpg")
        || combined.contains("audit")
        || combined.contains("polkit")
        || combined.contains("crypto")
        || combined.contains("cert")
    {
        "security"
    } else if combined.contains("print")
        || combined.contains("cups")
        || combined.contains("power")
        || combined.contains("battery")
        || combined.contains("thermal")
        || combined.contains("disk")
        || combined.contains("smart")
        || combined.contains("firmware")
        || combined.contains("nvidia")
        || combined.contains("amd")
        || combined.contains("usb")
        || combined.contains("sensor")
    {
        "hardware"
    } else if combined.contains("desktop")
        || combined.contains("plasma")
        || combined.contains("gnome")
        || combined.contains("wayland")
        || combined.contains("notif")
        || combined.contains("portal")
        || combined.contains("tray")
    {
        "desktop"
    } else if combined.contains("boot")
        || combined.contains("initrd")
        || combined.contains("kernel")
        || combined.contains("ramfs")
        || combined.contains("fsck")
    {
        "boot"
    } else {
        "system"
    };

    // On Windows raw_description is DisplayName which is already a friendly name!
    let display_name = if cfg!(target_os = "windows") && !raw_description.trim().is_empty() {
        raw_description.trim().to_string()
    } else {
        humanize_service_slug(base_no_ext)
    };

    let summary = if !is_installed {
        "Unidade referenciada pelo sistema, mas este serviço não está instalado".to_string()
    } else if !raw_description.trim().is_empty() && raw_description.trim() != unit_name {
        raw_description.trim().to_string()
    } else {
        format!("Serviço do sistema ({})", base_no_ext)
    };

    ServiceClassification {
        display_name,
        summary,
        category: cat.to_string(),
        category_label: service_category_label(cat).to_string(),
        status_label,
        boot_label,
        is_installed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_classification_examples() {
        // 1) Escaped autostart service
        let s = classify_service(
            r"app-nm\x2dapplet@autostart.service",
            "loaded",
            "active",
            "running",
            "generated",
            "NetworkManager Applet",
        );
        assert_eq!(s.display_name, "Ícone de Rede (NetworkManager)");
        assert_eq!(s.category, "network");
        assert_eq!(s.status_label, "Em Execução");
        assert_eq!(s.boot_label, "Gerado pelo Sistema");

        // 2) D-Bus transient unit
        let s = classify_service(
            "dbus-:1.1-org.kde.kded6@0.service",
            "loaded",
            "active",
            "running",
            "static",
            "dbus-:1.1-org.kde.kded6@0.service",
        );
        assert_eq!(s.display_name, "KDE Daemon de Serviços (D-Bus)");
        assert_eq!(s.category, "desktop");

        // 3) modprobe kernel module
        let s = classify_service(
            "modprobe@drm.service",
            "loaded",
            "inactive",
            "dead",
            "static",
            "Load Kernel Module drm",
        );
        assert_eq!(s.display_name, "Módulo do Kernel: drm");
        assert_eq!(s.category, "boot");
        assert!(s.summary.contains("vídeo"));

        // 4) Not-found ghost unit
        let s = classify_service(
            "auto-cpufreq.service",
            "not-found",
            "inactive",
            "dead",
            "static",
            "auto-cpufreq.service",
        );
        assert!(!s.is_installed);
        assert_eq!(s.status_label, "Não Instalado");

        // 5) AI service
        let s = classify_service(
            "ollama.service",
            "loaded",
            "active",
            "running",
            "enabled",
            "Ollama (managed by prowl-agent)",
        );
        assert_eq!(s.display_name, "Ollama (Servidor de IA Local)");
        assert_eq!(s.category, "ai");
        assert_eq!(s.boot_label, "Inicia no Boot");
    }
}
