# WebController — Briefing

> Entrevista concluída em 2026-12-17. O que foi **decidido por mim** (sem resposta explícita) está marcado como _[decisão minha]_.

## Problema
Jogar jogos que já existem no PC (Steam/Proton e emuladores) usando o celular como controle, no modelo da Netflix: a tela grande mostra um QR code, o celular abre uma página e vira o gamepad na hora, sem instalar nada.

## Usuários
Uso pessoal: o dono do PC e quem estiver na sala, na mesma rede local. Sem conta, sem nuvem, sem distribuição para terceiros.

## Escopo da primeira entrega
- **Servidor no PC (Linux)** em **Rust**, num binário único que:
  - cria **até 4 gamepads virtuais** via **uinput**, identificados como controle Xbox 360 para que Steam, Proton e emuladores reconheçam sem configuração;
  - serve a página do controle (embutida no binário) por HTTP e recebe os comandos por WebSocket na rede local;
  - gera o QR code com o endereço da LAN e um token de pareamento _[decisão minha: token aleatório na URL do QR, para outro aparelho da rede não entrar sem ler o QR]_;
  - gerencia os slots P1–P4: entrada, saída, reconexão do mesmo celular no mesmo slot e um gamepad por slot.
- **Janela de pareamento própria na TV** (o PC fica ligado na TV por HDMI): tela cheia com QR, endereço, slots P1–P4 com nome do aparelho, estado e latência, e a contagem de controles virtuais ativos. Fechar a janela não derruba os controles _[decisão minha]_.
- **Controle no celular (página web)**, com o celular deitado, **layout Xbox completo**: 2 analógicos, D-pad, A/B/X/Y, LB/RB, LT/RT, Select/Start/Guide, multitoque, indicador do slot e da latência, vibração ao tocar quando o navegador permitir.

## Fora do escopo
- Windows (ViGEmBus), macOS.
- App nativo Android/iOS e PWA instalável.
- Overlay por cima do jogo; QR só no terminal ou na bandeja.
- Streaming de vídeo para a TV (Sunshine/Moonlight/HLS) e app de Smart TV.
- Jogos próprios ou SDK de jogos para o celular.
- Acesso pela internet, contas, mais de 4 jogadores.
- Layout retrô alternativo e remapeamento de botões.
- Vibração vinda do jogo (force feedback do uinput de volta ao celular) _[decisão minha: fica para depois]_.

## Restrições
- Linguagem: Rust no servidor; HTML/CSS/JS sem dependência externa em tempo de execução no celular (nada de CDN).
- Plataforma: só Linux (máquina principal CachyOS, KDE/Wayland).
- O acesso ao `/dev/uinput` exige **regra udev** (instalada com sudo, uma vez); o servidor roda como usuário comum.
- Só rede local: porta TCP aberta apenas na LAN, sem UPnP. Porta padrão _[decisão minha]_: 7420, configurável.
- Sem dado sensível; nenhum token ou segredo gravado em arquivo versionado.

## O que já existe e não pode quebrar
Nada: pasta vazia, projeto novo. Projetos vizinhos (SwitchOS, Screen-Mirror, webvideo-caster) **não** são reaproveitados nem alterados nesta entrega.

## Estilo visual
**Dark Mode OLED** (`dark-mode-oled`, uistyleguide.com), variação **A** de `.argus/mockups/webcontroller.html`.
- Fundo `#000000`; superfície `#121212`; bordas `#1F2937` (hover `#374151`).
- Texto `#9CA3AF`; títulos `#FFFFFF`; foco: contorno de 2 px `#FFFFFF` afastado 3 px.
- Cores dos jogadores, tiradas da paleta do estilo _[decisão minha; no mockup o P2 estava rosa]_: P1 `#0080FF`, P2 `#39FF14`, P3 `#FFD700`, P4 `#BF00FF`.
- A/B/X/Y seguem a convenção Xbox (A verde, B vermelho `#FF5C5C`, X azul, Y amarelo). O vermelho fica fora da paleta do estilo de propósito, para respeitar a convenção.
- Botões em contorno de 2 px, preenchimento só ao pressionar; raio de 0,5–0,75 rem nos cartões; brilho só no destaque, nunca no texto.
- Fonte do sistema (`system-ui`) e monoespaçada para endereço e latência; respeitar `prefers-reduced-motion`.

## Critério de pronto
1. Com **2 celulares ao mesmo tempo**, um jogo da **Steam/Proton** reconhece os dois como controles Xbox e é jogável.
2. Um **emulador** (RetroArch ou similar) reconhece e mapeia os controles.
3. `evtest` mostra todos os botões e eixos (analógicos e gatilhos analógicos) respondendo em cada slot.
4. Ler o QR na TV leva ao controle em poucos segundos; desconectar e reconectar o celular volta ao mesmo slot.
5. Latência no Wi-Fi de casa abaixo de ~30 ms (mediana), mostrada no celular e na TV _[decisão minha: meta, não medida ainda]_.

## Riscos
- **Steam Input** pode duplicar ou reinterpretar o controle virtual: testar com o Steam Input ligado e desligado.
- **Página em HTTP (sem HTTPS)**: a Wake Lock API exige contexto seguro, então a tela do celular pode apagar no meio do jogo. Tela cheia e trava de orientação variam conforme o navegador; no iOS não há vibração.
- **Latência e perda no Wi-Fi** (rede 2.4 GHz congestionada): mitigar com mensagens pequenas, só o estado alterado e sem fila acumulada.
- **Multitoque** em dois analógicos ao mesmo tempo, com botões perto da borda, pode disparar os gestos do sistema (voltar, notificações).
- **Janela em tela cheia no KWin/Wayland** na TV (segunda tela) pode abrir no monitor errado.
- **Permissão do uinput**: sem a regra udev o servidor falha, e a mensagem de erro precisa dizer exatamente o comando que falta.
- O firewall da máquina pode bloquear a porta na LAN.

## Em aberto
- Toolkit da janela da TV (Tauri/WebView, egui ou janela de navegador em kiosk): a decidir no plano técnico.
- Se o Guide deve abrir o overlay da Steam (depende do teste com Steam Input).
- Jogo específico da Steam e emulador usados no teste de aceite.
