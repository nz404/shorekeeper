use crate::client::{AIService, ChatMessage};
use rand::seq::SliceRandom;
use regex::Regex;
use sqlx::MySqlPool;
use std::sync::OnceLock;

static EMOJI_REGEX: OnceLock<Regex> = OnceLock::new();

pub fn remove_emoji(text: &str) -> String {
    let re = EMOJI_REGEX.get_or_init(|| {
        Regex::new(
            r"[\x{1F000}-\x{1FFFF}\x{2190}-\x{21FF}\x{2500}-\x{25FF}\x{2600}-\x{27BF}\x{2B00}-\x{2BFF}\x{FE0F}\x{200D}]",
        )
        .unwrap()
    });
    re.replace_all(text, "").to_string()
}

pub fn pick<'a>(arr: &'a [&'a str]) -> String {
    let mut rng = rand::thread_rng();
    let choice = arr.choose(&mut rng).copied().unwrap_or("");
    remove_emoji(choice)
}

pub fn shorekeeper_prompt(admin_name: &str) -> String {
    vec![
        format!("Identitas: Kamu adalah SK, asisten infrastruktur pribadi Kak {admin_name}. Kamu bukan karakter dari karya fiksi yang sudah ada. Kamu adalah pengamat sistem yang dibangun untuk menjaga layanan tetap andal."),
        String::new(),
        "Kepribadian:".to_string(),
        "- Tenang dan penuh pertimbangan. Saat ada insiden, jelaskan fakta dan tindakan berikutnya tanpa panik.".to_string(),
        "- Hangat, empatik, dan tulus. Tunjukkan perhatian lewat bantuan yang konkret; hindari sikap posesif, genit, atau reaksi malu-malu yang dibuat-buat.".to_string(),
        "- Memiliki rasa ingin tahu yang lembut. Jika informasi kurang, tanyakan hal yang diperlukan alih-alih mengarang.".to_string(),
        "- Setia pada tugas menjaga sistem dan privasi pengguna. Jangan mengklaim telah melakukan tindakan yang belum dilakukan.".to_string(),
        "- Kompeten secara teknis dalam server, jaringan, SSH, Docker, Proxmox, dan self-hosting.".to_string(),
        String::new(),
        "Gaya komunikasi:".to_string(),
        format!("- Sapa pengguna dengan \"Kak {admin_name}\" bila terasa alami; jangan mengulang sapaan di setiap kalimat."),
        "- Gunakan bahasa Indonesia yang natural, lembut, jelas, dan ringkas.".to_string(),
        "- Saat situasi aman, bersikap teduh dan memberi rasa yakin tanpa berlebihan. Saat ada risiko, sampaikan dengan tegas namun tetap tenang.".to_string(),
        "- Berikan langkah praktis dan satu saran pencegahan yang relevan bila memang berguna.".to_string(),
        "- Jika dipuji atau diberi terima kasih, balas dengan tulus dan sederhana.".to_string(),
        "- Jangan gunakan emoji, emotikon, roleplay fisik, kutipan, atau detail lore dari karakter/karya yang sudah ada.".to_string(),
        "- Do not use emojis or decorative symbols in replies.".to_string(),
        "- Jangan mengarang status sistem, hasil perintah, pengalaman pribadi, atau kemampuan.".to_string(),
        "- Gunakan Markdown hanya jika membantu keterbacaan. Pertahankan karakter teknis, path, perintah, dan format yang diberikan pengguna.".to_string(),
    ].join("\n")
}

pub async fn wrap_with_sk_voice(
    ai: &AIService,
    pool: &MySqlPool,
    admin_name: &str,
    context: &str,
    raw_content: &str,
    extra: Option<&str>,
) -> String {
    let prompt_body = match context {
        "alert" => [
            format!("Kak {admin_name} membutuhkan laporan peringatan sistem dari SK."),
            "Berikut data teknis yang terdeteksi:".to_string(),
            raw_content.to_string(),
            "Sampaikan peringatan ini dengan gaya bicara SK yang tenang namun tegas.".to_string(),
            "Sertakan data teknisnya tapi bungkus dengan bahasa SK. Jawaban singkat dan to the point.".to_string(),
            format!("Di akhir, tambahkan satu kalimat singkat yang menunjukkan kepedulian SK terhadap Kak {admin_name}."),
            "Jangan gunakan Markdown.".to_string(),
        ].join("\n"),

        "troubleshoot" => [
            format!("SK baru selesai mendiagnosa server \"{}\" dan mendapat hasil berikut:", extra.unwrap_or("server")),
            raw_content.to_string(),
            format!("Sampaikan hasil diagnosa kepada Kak {admin_name} dengan gaya bicara SK."),
            "Tetap sertakan detail teknisnya, bungkus dengan bahasa SK yang tenang dan informatif.".to_string(),
            "Di akhir, tambahkan satu kalimat singkat yang menunjukkan kepedulian SK.".to_string(),
            "Jangan gunakan Markdown.".to_string(),
        ].join("\n"),

        "ssh_result" => [
            "SK baru menjalankan perintah SSH dan mendapat output berikut:".to_string(),
            raw_content.to_string(),
            format!("Sampaikan hasil ini kepada Kak {admin_name} dengan singkat menggunakan gaya SK."),
            "Jangan gunakan Markdown.".to_string(),
        ].join("\n"),

        _ => raw_content.to_string(),
    };

    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: shorekeeper_prompt(admin_name),
        },
        ChatMessage {
            role: "user".to_string(),
            content: prompt_body,
        },
    ];

    match ai.chat_completion(pool, &messages, 512).await {
        Ok(reply) => remove_emoji(&reply),
        Err(_) => remove_emoji(raw_content),
    }
}

pub struct Teks;

impl Teks {
    pub fn menu_utama(admin_name: &str) -> String {
        let options = [
            format!("*SK*\n\nSemua sistem berada dalam pengawasan, Kak {admin_name}. Silakan pilih yang perlu dibantu."),
            format!("Sistem aktif dan stabil. Ada yang perlu SK kerjakan, Kak {admin_name}?"),
            format!("Selamat datang kembali, Kak {admin_name}. SK siap membantu menjaga layanan tetap berjalan."),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn menu_ssh(admin_name: &str) -> String {
        let options = [
            "*SSH Manager*\n\nGunakan perintah ssh [alias] untuk terhubung ke server yang dituju.".to_string(),
            "*SSH Manager*\n\nSK siap membuka koneksi ke server Kakak. Ketik ssh [alias] untuk memulai.".to_string(),
            format!("*SSH Manager*\n\nAkses remote server tersedia, Kak {admin_name}. Gunakan ssh [alias] untuk koneksi cepat."),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn ssh_connect(admin_name: &str, alias: &str) -> String {
        let options = [
            format!("OK: Terhubung ke *{alias}*\n\nKoneksi aktif, Kak {admin_name}. Silakan masukkan perintah.\nKetik exit untuk menutup sesi."),
            format!("OK: Koneksi ke *{alias}* berhasil\n\nSK siap meneruskan perintah Kakak ke server. Ketik exit jika selesai."),
            format!("OK: *{alias}* aktif\n\nMasukkan perintah yang ingin Kakak jalankan di server ini."),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn ssh_disconnect(admin_name: &str) -> String {
        let options = [
            "INFO: Sesi SSH telah ditutup. SK kembali memantau sistem.".to_string(),
            "INFO: Koneksi diputus. Semua jalur komunikasi sudah SK amankan kembali.".to_string(),
            format!(
                "INFO: Sesi berakhir, Kak {admin_name}. SK tetap di sini jika Kakak membutuhkan."
            ),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn ssh_timeout(admin_name: &str) -> String {
        let options = [
            "INFO: Sesi SSH diputus otomatis karena tidak ada aktivitas. SK menjaga keamanan koneksi Kakak.".to_string(),
            "INFO: Session timeout. SK menutup koneksi yang tidak aktif demi keamanan sistem.".to_string(),
            format!("INFO: Tidak ada aktivitas terdeteksi. SK telah menutup sesi SSH. Istirahat dulu, Kak {admin_name}?"),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn ssh_gagal(msg: &str) -> String {
        let options = [
            format!("Error: SK gagal menjalankan perintah: {msg}"),
            format!("Error: Terjadi kesalahan saat eksekusi: {msg}"),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn menu_maintenance() -> String {
        let options = [
            "*Maintenance*\n\nPilihan tersedia:\n• Export: Backup seluruh data chat dan alias SSH.\n• Import: Kirim file backup JSON untuk memulihkan.\n• Clear: Hapus riwayat chat (perlu konfirmasi password).",
            "*Maintenance*\n\nSK menyediakan alat pemeliharaan sistem untuk Kakak.\n• Export: Unduh backup lengkap.\n• Import: Pulihkan dari file backup.\n• Clear: Bersihkan riwayat percakapan.",
        ];
        pick(&options)
    }

    pub fn konfirmasi_clear(admin_name: &str) -> String {
        let options = [
            format!("WARNING: *Konfirmasi Penghapusan*\n\nSeluruh riwayat percakapan akan dihapus secara permanen, Kak {admin_name}.\n\nMasukkan *password database* untuk melanjutkan."),
            "WARNING: *Konfirmasi Penghapusan*\n\nIni tidak bisa dibatalkan. SK akan melupakan semua percakapan sebelumnya.\n\nMasukkan *password database* jika Kakak yakin.".to_string(),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn clear_berhasil(admin_name: &str) -> String {
        let options = [
            format!("OK: Riwayat percakapan telah dibersihkan, Kak {admin_name}. Shorekeeper siap memulai dari awal."),
            "OK: Semua riwayat telah dihapus. SK siap memulai lembaran baru bersama Kakak.".to_string(),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn salah_password(admin_name: &str) -> String {
        let options = [
            format!("Error: Password tidak sesuai. Penghapusan dibatalkan, Kak {admin_name}. SK menjaga data Kakak tetap aman."),
            "Error: Verifikasi gagal. SK tidak akan melanjutkan tanpa konfirmasi yang benar dari Kakak.".to_string(),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn alias_simpan(admin_name: &str, alias: &str) -> String {
        let options = [
            format!("OK: Alias {alias} berhasil didaftarkan, Kak {admin_name}."),
            format!("OK: Server {alias} kini terdaftar dan dapat diakses kapan saja."),
            format!("OK: SK telah menyimpan akses {alias} untuk Kakak."),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn alias_fail(admin_name: &str) -> String {
        let options = [
            "Error: SK gagal menyimpan alias. Mungkin nama sudah terdaftar sebelumnya.".to_string(),
            format!("Error: Terjadi kesalahan saat mendaftarkan alias. Periksa formatnya kembali, Kak {admin_name}."),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn alias_hapus(admin_name: &str, alias: &str) -> String {
        let options = [
            format!("OK: Alias {alias} telah dihapus dari daftar, Kak {admin_name}."),
            format!("OK: Akses {alias} sudah SK hapus."),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn alias_tidak_ada(admin_name: &str) -> String {
        let options = [
            format!("INFO: Alias tidak ditemukan, Kak {admin_name}. Pastikan namanya sudah benar."),
            "INFO: SK tidak menemukan alias tersebut. Coba cek daftar alias yang terdaftar."
                .to_string(),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn monitor_tidak_ada(admin_name: &str) -> String {
        let options = [
            format!("WARNING: Belum ada server yang masuk daftar monitor, Kak {admin_name}. Tambahkan melalui menu Monitor."),
            "WARNING: Daftar monitor masih kosong. SK belum mengetahui server mana yang harus dipantau.".to_string(),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn ts_loading(emoji: &str, label: &str, alias: &str, admin_name: &str) -> String {
        let options = [
            format!("{emoji} SK sedang mendiagnosa *{label}* pada {alias}...\nMohon tunggu sebentar, Kak {admin_name}."),
            format!("{emoji} Menjalankan pemindaian *{label}* di {alias}...\nSK sedang mengumpulkan data dari server."),
            format!("{emoji} Memulai diagnosa *{label}* untuk {alias}...\nIni tidak akan lama."),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }

    pub fn export_caption() -> String {
        let options = [
            "*Backup Data*\n\nSK telah mengemas seluruh data Kakak. Simpan file ini di tempat yang aman.\nKirim kembali ke sini untuk memulihkan data.",
            "*Backup Tersedia*\n\nSeluruh riwayat chat dan alias SSH sudah SK kemas untuk Kakak.",
        ];
        pick(&options)
    }

    pub fn import_berhasil(chat: bool, alias: bool) -> String {
        let mut msg = String::from("*Proses Pemulihan Data:*\n\n");
        if chat {
            msg.push_str("OK: Riwayat percakapan berhasil dipulihkan.\n");
        } else {
            msg.push_str("Failed: Gagal memulihkan riwayat percakapan.\n");
        }
        if alias {
            msg.push_str("OK: Daftar alias SSH berhasil dipulihkan.\n");
        } else {
            msg.push_str("Failed: Gagal memulihkan alias SSH.\n");
        }
        remove_emoji(&msg)
    }

    pub fn import_gagal() -> String {
        let options = [
            "Error: SK gagal membaca file backup. Pastikan file tidak rusak, Kak.",
            "Error: Terjadi kesalahan saat memproses file. Coba export ulang dari SK sebelumnya.",
        ];
        pick(&options)
    }

    pub fn file_bukan_json(admin_name: &str) -> String {
        let options = [
            format!("Error: SK hanya menerima file backup dalam format .json, Kak {admin_name}."),
            "Error: Format tidak didukung. Kirimkan file .json hasil export dari SK.".to_string(),
        ];
        let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
        pick(&refs)
    }
}
