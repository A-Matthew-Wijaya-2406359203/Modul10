# Module 10 - Asynchronous Programming

**Signature:** Matthew's Computer

## Overview Singkat

Async programming memungkinkan program menangani banyak pekerjaan tanpa harus menunggu satu proses selesai dulu secara blocking. Di Rust, konsep utama yang sering dipakai adalah `future`, `task`, `executor`, dan `spawner`.

## Experiment 1.1

### Apa yang dilakukan
- Mengimplementasikan contoh original `executor` + `TimerFuture` dari Async Book pada folder `timer/`.
- Menyesuaikan output menjadi:
  - `Matthew's Computer: howdy!`
  - `Matthew's Computer: done!`

### Cara menjalankan
```bash
cd timer
cargo run
```

### Expected result
Program mencetak `howdy!`, lalu menunggu sekitar 2 detik, lalu mencetak `done!`.

### Penjelasan delay
Delay terjadi karena `TimerFuture::new(Duration::new(2, 0)).await` membuat `future` berada pada status `Pending` sampai thread timer selesai tidur 2 detik, lalu `waker` membangunkan task agar dipoll ulang oleh `executor`.

### Screenshot
![Experiment 1.1](images/experiment-1-1.png)

## Experiment 1.2

### Apa yang dilakukan
- Menambahkan `println!("Matthew's Computer: hey hey");` tepat setelah `spawner.spawn(...)`.
- Tujuannya untuk melihat bahwa kode sinkron setelah `spawn` bisa langsung lanjut, sementara `task` async baru dijalankan oleh `executor`.

### Cara menjalankan
```bash
cd timer
cargo run
```

### Expected result
Urutan umum output:
- `Matthew's Computer: hey hey`
- `Matthew's Computer: howdy!`
- (sekitar 2 detik)
- `Matthew's Computer: done!`

### Refleksi
`spawn` tidak langsung mengeksekusi seluruh isi `future` sampai selesai, tetapi mendaftarkan `future/task` ke antrean. Setelah itu, `executor` yang mengambil task dari queue dan melakukan `poll` secara bertahap. Karena itu, `hey hey` bisa tampil lebih cepat daripada penyelesaian task async.

### Screenshot
![Experiment 1.2](images/experiment-1-2.png)

## Experiment 1.3

### Apa yang dilakukan
- Mengubah program agar melakukan `spawn` untuk beberapa task sekaligus (`Task 1`, `Task 2`, `Task 3`).
- Setiap task punya delay berbeda agar terlihat asynchronous scheduling.
- Menjaga `drop(spawner)` di kode final agar program terminate dengan benar.
- Menguji juga versi tanpa `drop(spawner)` untuk melihat efek executor menunggu terus.

### Cara menjalankan
```bash
cd timer
cargo run
```

### Expected result
- Dengan multiple spawn, semua task mencetak `howdy`, lalu `done` sesuai delay.
- Dengan `drop(spawner)`, executor selesai secara natural setelah queue task habis.
- Tanpa `drop(spawner)`, receiver pada executor tetap menunggu karena channel belum ditutup.

### Refleksi
`spawner` bertugas memasukkan `future/task` ke task queue. `executor` bertugas mengambil task dari queue dan mem-`poll` future sampai `Ready`. Proses `spawn` berarti mendaftarkan unit kerja async ke sistem eksekusi. Relasinya: spawned futures masuk antrean melalui `spawner`, lalu dieksekusi bertahap oleh `executor`. `drop(spawner)` menutup sisi pengirim channel ketika tidak ada task baru lagi, sehingga `executor` tahu kapan harus berhenti menunggu.

### Screenshot
![Experiment 1.3 Multiple Spawn](images/experiment-1-3-multiple-spawn.png)
![Experiment 1.3 Without Drop](images/experiment-1-3-without-drop.png)
![Experiment 1.3 With Drop](images/experiment-1-3-with-drop.png)

## Experiment 2.1

### Apa yang dilakukan
- Menambahkan aplikasi `broadcast-chat/` berbasis websocket dengan mode `server` dan `client`.
- Server menerima banyak client dan broadcast setiap pesan text ke semua client yang terhubung.

### Cara menjalankan
Terminal 1 (server):
```bash
cd broadcast-chat
cargo run -- server
```

Terminal 2, 3, 4 (3 client):
```bash
cd broadcast-chat
cargo run -- client
```

### Expected result
Saat satu client mengirim text, client lain menerima text tersebut karena server melakukan broadcast ke semua koneksi aktif.

### Refleksi
Alur dasarnya: client kirim message ke server, lalu server menaruh message ke broadcast channel, dan setiap koneksi client mengambil message dari channel tersebut untuk ditampilkan. Ini memperlihatkan pola one-to-many communication.

### Screenshot
![Experiment 2.1](images/experiment-2-1.png)

## Experiment 2.2

### Apa yang dilakukan
- Mengubah port websocket dari `2000` menjadi `8080`.
- Perubahan ada di `broadcast-chat/src/main.rs` pada:
  - `WS_ADDR`
  - `WS_URL`

### Cara menjalankan
```bash
cd broadcast-chat
cargo run -- server
```
Lalu di terminal lain:
```bash
cd broadcast-chat
cargo run -- client
```

### Expected result
Chat tetap berjalan normal, tetapi sekarang menggunakan `ws://127.0.0.1:8080`.

### Refleksi
Server dan client wajib memakai port yang sama karena client harus terhubung ke socket yang benar. Aplikasi ini menggunakan protocol websocket (`ws://`), dan URL websocket didefinisikan pada konstanta `WS_URL`.

### Screenshot
![Experiment 2.2](images/experiment-2-2.png)

## Experiment 2.3

### Apa yang dilakukan
- Mengubah format pesan broadcast menjadi menyertakan sender IP dan port.
- Format baru: `From <ip:port>: <message>`.
- Perubahan utama ada di `broadcast-chat/src/main.rs` pada fungsi `handle_connection`, tepatnya saat server menerima text dari client dan sebelum broadcast.

### Cara menjalankan
```bash
cd broadcast-chat
cargo run -- server
```
Lalu jalankan beberapa client:
```bash
cargo run -- client
```

### Expected result
Setiap client menerima pesan dengan identitas pengirim, misalnya: `From 127.0.0.1:54321: hello`.

### Refleksi
IP dan port pengirim membantu debugging, tracing koneksi, dan membedakan sumber pesan saat banyak client aktif. Flow-nya: client kirim text ke server, server format ulang dengan `peer_addr`, lalu server broadcast ke semua client melalui channel.

### Screenshot
![Experiment 2.3](images/experiment-2-3.png)

## Experiment 3.1

### Apa yang dilakukan
- Menambahkan webclient chat berbasis Yew pada folder `yew-chat/`.
- Client terkoneksi ke websocket server di `ws://127.0.0.1:8080`.
- Menyediakan form kirim pesan dan daftar pesan masuk di browser.

### Required tools
- Rust + `wasm32-unknown-unknown` target
- `trunk`

### Cara menjalankan websocket server
```bash
cd broadcast-chat
cargo run -- server
```

### Cara menjalankan Yew webclient
```bash
cd yew-chat
trunk serve
```

### Cara membuka di browser
Buka URL yang ditampilkan `trunk` (biasanya `http://127.0.0.1:8080` atau port lain yang tersedia).

### Expected result
Halaman webchat tampil di browser, input pesan bisa dipakai, dan pesan dari websocket server bisa muncul di area list.

### Refleksi
Webchat Yew ini bertindak sebagai websocket client: saat app load, koneksi dibuka ke server; saat user submit pesan, client mengirim text ke server; saat server broadcast text, client menerima stream message dan merender ulang UI.

### Screenshot
![Experiment 3.1](images/experiment-3-1.png)

## Experiment 3.2

### Apa yang dilakukan
- Menambahkan tampilan kreatif pada webclient:
  - Header baru: **Rust Relay Room**.
  - Welcome sentence yang lebih ramah.
  - Styling custom (`style.css`) untuk background, panel, composer, dan message bubble.
  - Ikon `💬` pada item pesan.
- Tetap mempertahankan behavior chat realtime.

### Cara menjalankan
```bash
cd yew-chat
trunk serve
```

### Expected result
UI webchat tampil lebih menarik dan tetap bisa kirim/terima pesan websocket seperti sebelumnya.

### Refleksi
Perubahan UI meningkatkan UX karena struktur informasi lebih jelas (hero + chat card), area pesan lebih nyaman dibaca, dan identitas visual aplikasi terasa lebih kuat. File yang dimodifikasi: `yew-chat/src/main.rs`, `yew-chat/index.html`, dan `yew-chat/style.css`.

### Screenshot
![Experiment 3.2](images/experiment-3-2.png)

## Daftar Commit (Exact)
- Experiment 1.1: Original timer from the book
- Experiment 1.2: Understanding how it works.
- Experiment 1.3: Multiple Spawn and removing drop
- Experiment 2.1: Original code, and how it run
- Experiment 2.2: Modifying port
- Experiment 2.3: Small changes, add IP and Port
- Experiment 3.1: Original code
- Experiment 3.2: Be Creative!
