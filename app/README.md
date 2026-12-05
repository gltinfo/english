# Sound App (`sound-app`) — Thử nghiệm T4.1 (Dioxus Mobile)

Ứng dụng thử nghiệm chứng minh luồng: **Giữ nút `#FF8A1F` → ghi âm 16 kHz mono PCM → gửi qua WebSocket tới `sound-server` (`GET /ws/echo`) → nhận lại nguyên văn → phát ra loa và đo độ trễ khứ hồi (ms)**.

## 1. Phiên bản & cài đặt Dioxus CLI

| Thành phần | Phiên bản đã dùng | Ghi chú |
|---|---|---|
| `dioxus` crate | `0.7` (mới nhất ổn định `0.7.10`) | Feature `mobile` bật trong `app/Cargo.toml` |
| `dioxus-cli` (`dx`) | `0.7.11` | Bản vá CLI tương thích Dioxus `0.7.10` |
| `cpal` | `0.18` (mới nhất `0.18.2`) | AAudio trên Android (API 26+), CoreAudio trên iOS |
| `tokio-tungstenite` | `0.30` (`0.30.0`) | WebSocket client `ws://` (không kéo OpenSSL lên NDK) |

Cài đặt `dioxus-cli` bản ổn định khớp với crate:

```bash
# Cách 1 (nhanh — tải binary dựng sẵn nếu đã cài cargo-binstall)
cargo binstall dioxus-cli@0.7.11

# Cách 2 (biên dịch từ crates.io)
cargo install dioxus-cli@0.7.11 --locked

# Kiểm tra CLI và môi trường mobile
dx --version
dx doctor
```

---

## 2. Cài đặt môi trường Android (Linux / macOS / Windows)

1. Cài **JDK 17** (bắt buộc cho Gradle của Android Gradle Plugin).
2. Cài **Android Studio** (hoặc `sdkmanager`) và tải tối thiểu:
   - **Android SDK Platform** (API 35)
   - **Android SDK Build-Tools** (35.x)
   - **Android SDK Platform-Tools** (`adb`)
   - **NDK (Side by side)** (khuyến nghị `27.x` hoặc `26.x`)
   - **Android Emulator** + 1 system image (ví dụ `API 34 Google APIs arm64-v8a` hoặc `x86_64`)
3. Khai báo biến môi trường trong `~/.bashrc` hoặc `~/.zshrc`:

```bash
export JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64        # đổi theo máy bạn
export ANDROID_HOME="$HOME/Android/Sdk"                    # macOS: "$HOME/Library/Android/sdk"
export NDK_HOME="$(ls -d "$ANDROID_HOME"/ndk/* | tail -1)"
export ANDROID_NDK_HOME="$NDK_HOME"
export PATH="$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$PATH"
```

4. Cài target Rust cho Android:

```bash
rustup target add \
  aarch64-linux-android \
  armv7-linux-androideabi \
  x86_64-linux-android
```

---

## 3. Cài đặt môi trường iOS (chỉ trên macOS)

1. Cài **Xcode** từ Mac App Store, mở Xcode 1 lần để chấp nhận license và tải **iOS Simulator Runtime** mới nhất.
2. Cài Xcode Command Line Tools và chọn Xcode active:

```bash
xcode-select --install
sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
```

3. Cài target Rust cho iOS (máy thật & Simulator):

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

> Lưu ý: Để chạy trên iPhone/iPad thật cần đăng nhập Apple ID trong **Xcode → Settings → Accounts** và cấu hình provisioning profile/bundle identifier (tài khoản Apple miễn phí chạy test qua USB được 7 ngày).

---

## 4. Chạy thử nghiệm (máy ảo & máy thật)

### Bước A — Bật WebSocket Echo Server trên máy dev

Feature `spike` mặc định **tắt** để không mở endpoint thử nghiệm ở production:

```bash
cargo run -p sound-server --features spike
```

Server mặc định lắng nghe `0.0.0.0:3000`, route `GET /ws/echo`.

### Bước B — Chạy trên máy ảo Android (Android Emulator)

1. Khởi động máy ảo từ Android Studio hoặc `emulator -avd <tên_avd>`.
2. Chuyển tiếp cổng `3000` để `ws://127.0.0.1:3000/ws/echo` trong emulator nối thẳng về máy dev:

```bash
adb reverse tcp:3000 tcp:3000
```

3. Chạy app Dioxus (chọn 1 trong 2 cách):

```bash
cd app
dx serve --android
```

Hoặc gõ địa chỉ `ws://10.0.2.2:3000/ws/echo` vào ô nhập URL trên màn hình app (IP loopback đặc biệt của Android Emulator).

### Bước C — Chạy trên máy Android thật

1. Bật **Developer options → USB debugging** trên điện thoại, cắm cáp USB và bấm **Allow USB debugging**.
2. Kiểm tra máy đã nhận: `adb devices` (trạng thái `device`).
3. Chọn **1 trong 2** cách nối server:
   - Qua cáp USB (khuyến nghị, độ trễ thấp nhất): chạy `adb reverse tcp:3000 tcp:3000` rồi giữ nguyên `ws://127.0.0.1:3000/ws/echo`.
   - Qua Wi-Fi cùng mạng LAN: đổi ô URL trên app thành `ws://<IP-LAN-máy-dev>:3000/ws/echo` (nhớ mở cổng 3000 trên firewall).
4. Build và cài lên máy thật:

```bash
cd app
dx serve --android --device true
```

Nếu `dx serve --android --device true` không nhận diện device trên phiên bản OS của bạn, đóng gói APK rồi cài thủ công qua `adb`:

```bash
cd app
dx bundle --android
# Tìm file .apk trong ../target/dx/sound-app/bundle/android/... rồi cài:
adb install -r ../target/dx/sound-app/bundle/android/app-debug.apk
```

5. Lần đầu mở app, bấm **Cho phép (Allow)** khi Android hỏi quyền ghi âm (`RECORD_AUDIO`). Giữ nút cam **Giữ để nói** ~2 giây rồi thả → nghe lại giọng mình và xem số `Độ trễ khứ hồi: ... ms`.

### Bước D — Chạy trên iOS Simulator & iPhone thật (macOS)

```bash
cd app
# iOS Simulator (truy cập trực tiếp ws://127.0.0.1:3000/ws/echo)
dx serve --ios

# iPhone thật (cùng Wi-Fi với máy Mac, đổi URL thành ws://<IP-LAN-máy-Mac>:3000/ws/echo)
dx serve --ios --device true
```

> Lưu ý quan trọng cho iOS: `cpal` 0.18 chưa tự động chuyển `AVAudioSession` sang category `PlayAndRecord`. Khi thử ghi âm thật trên iOS trong T4.1, cần thêm bước gọi `AVAudioSession.sharedInstance().setCategory(.playAndRecord)` + `setActive(true)` bằng `objc2-avf-audio` hoặc chuyển sang plugin Swift `AVAudioEngine`.

---

## 5. Lỗi thường gặp & cách xử lý

| Triệu chứng | Nguyên nhân | Cách khắc phục |
|---|---|---|
| `dx` báo thiếu NDK hoặc `JAVA_HOME` | Sai đường dẫn JDK 17 / `NDK_HOME` | Chạy `dx doctor`, kiểm tra đúng JDK 17 và `ls "$NDK_HOME/toolchains/llvm"` |
| App Android vừa giữ nút đã báo `Không mở được micro` / AAudio error | Người dùng từ chối quyền runtime `RECORD_AUDIO` hoặc `MainActivity.kt` chưa chạy xin quyền | Vào Cài đặt ứng dụng cấp quyền Micro, hoặc chạy `adb shell pm grant com.soundisland.app android.permission.RECORD_AUDIO` |
| Emulator không ghi được tiếng | Virtual microphone của emulator đang tắt | Mở Extended Controls (`...`) của Emulator → **Microphone** → bật **Virtual microphone uses host audio input** |
| Android báo `Cleartext HTTP/WS traffic not permitted` hoặc không nối được `ws://` | Thiếu `uses_cleartext_traffic = true` hoặc chưa chạy `adb reverse` / chặn firewall | Kiểm tra `[android.application] uses_cleartext_traffic = true` trong `app/Dioxus.toml`; chạy lại `adb reverse tcp:3000 tcp:3000`; kiểm tra server chạy với `--features spike` |
| `404 Not Found` khi kết nối `GET /ws/echo` | Quên bật feature `spike` ở `sound-server` | Dừng server và chạy lại bằng `cargo run -p sound-server --features spike` |
| Chạy `cargo clippy -p sound-app --features desktop` báo thiếu `webkit2gtk` / `alsa` trên Linux | Preview desktop trên Linux dùng WebKitGTK + ALSA | Cài `sudo apt-get install -y libwebkit2gtk-4.1-dev libasound2-dev` nếu muốn preview desktop trên Linux |
| Cài lên Android 15+ bị cảnh báo `16 KB ELF alignment` khi chuẩn bị đưa lên Google Play | Sửa lỗi linker `16 KB page alignment` của Dioxus CLI mới nằm ở `v0.8.0-alpha.4` (`#6051`), chưa backport về `0.7.11` | Test dev trên máy thật vẫn chạy bình thường; trước khi phát hành Store sẽ cần nâng CLI lên bản có patch 16 KB hoặc truyền `-C link-arg=-Wl,-z,max-page-size=16384` |
