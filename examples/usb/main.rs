fn main() -> Result<(), Box<dyn std::error::Error>> {
    let devices = nusb::list_devices()?;
    let mut device_count = 0;

    for device in devices {
        device_count += 1;
        println!(
            "USB 장치 #{device_count}: {:04x}:{:04x}",
            device.vendor_id(),
            device.product_id()
        );
        println!("  제조사: {}", device.manufacturer_string().unwrap_or("(알 수 없음)"));
        println!("  제품명: {}", device.product_string().unwrap_or("(알 수 없음)"));
        println!(
            "  클래스/서브클래스/프로토콜: {:02x}/{:02x}/{:02x}",
            device.class(),
            device.subclass(),
            device.protocol()
        );
    }

    if device_count == 0 {
        println!("연결된 USB 장치를 찾지 못했습니다.");
    } else {
        println!("총 {device_count}개의 USB 장치를 찾았습니다.");
    }

    Ok(())
}
