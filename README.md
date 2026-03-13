# rust_swift_combine
把Rust產出的二進制檔，轉給Swift使用…

## 編成`.a`檔
```bash
cargo clean
cargo build --target aarch64-apple-ios --release
cargo build --target aarch64-apple-ios-sim --release
```

## 產生`.xcframework`
```bash
xcodebuild -create-xcframework \
  -library target/aarch64-apple-ios/release/librust_caesar.a \
  -headers headers \
  -library target/aarch64-apple-ios-sim/release/librust_caesar.a \
  -headers headers \
  -output CaesarRust.xcframework
```

## 結果
https://github.com/user-attachments/assets/47a384f9-0060-4e66-844e-266c5079d1b3
