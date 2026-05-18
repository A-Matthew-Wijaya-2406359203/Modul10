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
