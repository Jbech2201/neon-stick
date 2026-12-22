# NEON STICK

Game arena hover twin-stick. Simulasi jalan di **Rust**, visual di **Three.js**, kontrol analog dari **HP**.

## Jalanin di Ubuntu

```bash
cd ~/neon-stick
chmod +x run.sh
./run.sh
```

Lalu:

1. Di laptop buka [http://127.0.0.1:8787](http://127.0.0.1:8787)
2. HP dan laptop harus satu Wi-Fi
3. Scan QR di layar, atau buka URL `/stick` yang muncul di terminal
4. Putar HP ke landscape

Kalau HP tidak bisa buka, izinkan port 8787:

```bash
sudo ufw allow 8787/tcp
```

## Kontrol

**HP Remote Stick**
- Stick kiri: gerak
- Stick kanan: bidik, tahan untuk tembak
- BOOST: tahan
- DASH: sekali
- START: mulai / ulang

**Laptop (cadangan)**
- WASD / panah: gerak
- Mouse: bidik
- Klik / J: tembak
- Shift: boost
- Space: dash
- Enter: mulai

## Isi pickup

- Kuning: skor
- Hijau: heal
- Cyan: rapid fire
- Magenta: shield
