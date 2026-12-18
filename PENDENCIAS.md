# Pendências

- [x] Briefing por entrevista (BRIEFING.md)
- [x] Estilo visual escolhido: Dark Mode OLED (mockup A)
- [x] Aprovar o briefing e os próximos passos (2026-12-17)
- [x] Regra udev para /dev/uinput: nesta máquina o acesso já vem do `uaccess` (60-steam-input.rules, 60-sunshine.rules, 70-openghub.rules); regra própria só no empacotamento
- [x] Instalar evtest: `sudo pacman -S --needed evtest`
- [x] Spike: gamepad Xbox 360 virtual via uinput em Rust (045e:028e; evtest confirma botões, analógicos, gatilhos e D-pad; a Steam recebeu os eventos no modo demo)
- [x] Servidor HTTP + WebSocket com página embutida, QR e token de pareamento (2026-12-17)
- [x] Slots P1–P4 com reconexão no mesmo slot (prazo de reserva de 15 s, configurável por WEBCONTROLLER_GRACE_SECS)
- [x] Acesso do celular de fora da LAN: túnel Cloudflare quick (cloudflared), ~50 ms de média e 72 ms de máximo (2026-12-18)
- [ ] Página do controle (Xbox completo, paisagem, multitoque, latência): versão completa escrita em web/index.html; falta validar no celular
- [ ] Personalizar tamanho e posição dos controles (modo ⚙, salvo no localStorage): escrito; falta validar no celular
- [ ] Janela de pareamento na TV (decidir o toolkit)
- [ ] Teste de aceite: 2 celulares + jogo Steam + emulador
