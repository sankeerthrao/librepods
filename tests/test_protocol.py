"""
LibrePods Protocol Test Suite — Comprehensive tests for AAP/AACP packet parsing.
Based on real packet captures documented in AAP Definitions.md.
Copyright (C) 2025 LibrePods contributors — GPL-3.0-or-later
"""
import struct, unittest
from typing import List, Optional, Tuple

AACP_HEADER = bytes([0x04,0x00,0x04,0x00])
HANDSHAKE = bytes.fromhex("00000400010002000000000000000000")
OPCODES = {0x0004:"Battery",0x0006:"EarDetection",0x0009:"Control",0x000F:"NotifReq",
           0x0017:"HeadTracking",0x001A:"Rename",0x001D:"Metadata",0x004B:"CA",0x004D:"FeatureEnable",0x0053:"Accessibility"}
NOISE_MODES = {1:"Off",2:"ANC",3:"Transparency",4:"Adaptive"}
BATTERY_COMP = {0x02:"Right",0x04:"Left",0x08:"Case"}
CHARGE_STATE = {0:"Unknown",1:"Charging",2:"Discharging",4:"Disconnected"}
POD_STATUS = {0:"InEar",1:"OutOfEar",2:"InCase"}
BLE_MODELS = {0x0220:"AirPods1",0x0F20:"AirPods2",0x1320:"AirPods3",0x1920:"AirPods4",
              0x1B20:"AirPods4ANC",0x0A20:"AirPodsMax",0x1F20:"AirPodsMaxUSBC",
              0x0E20:"AirPodsPro",0x1420:"AirPodsPro2",0x2420:"AirPodsPro2USBC"}
CTRL_IDS = {0x01:"MicMode",0x05:"ButtonSend",0x06:"OwnsConn",0x0A:"EarDetect",0x0D:"ListeningMode",
            0x12:"VoiceTrigger",0x14:"SingleClick",0x15:"DoubleClick",0x16:"ClickHold",
            0x17:"DblClickInterval",0x18:"ClickHoldInterval",0x1A:"ListenModeConfig",
            0x1B:"OneBudANC",0x1C:"CrownRotation",0x1E:"AutoAnswer",0x1F:"ChimeVol",
            0x20:"AutoConnect",0x28:"ConvDetect",0x2E:"AutoANCStr",0x31:"InCaseTone",
            0x33:"HearingAssist",0x34:"AllowOff",0x35:"SleepDetect",0x39:"RawGestures"}

def parse_header(data: bytes) -> Tuple[int, bytes]:
    if len(data) < 6: raise ValueError(f"Too short: {len(data)}")
    if data[:4] != AACP_HEADER: raise ValueError(f"Bad header")
    return int.from_bytes(data[4:6],'little'), data[6:]

def build_control(ident: int, d1: int=0, d2: int=0) -> bytes:
    return AACP_HEADER + b'\x09\x00' + bytes([ident, d1, d2, 0, 0])

def build_rename(name: str) -> bytes:
    nb = name.encode('utf-8')
    return AACP_HEADER + b'\x1A\x00' + bytes([1, len(nb), 0]) + nb

def parse_battery(data: bytes) -> list:
    count, results, off = data[0], [], 1
    for _ in range(count):
        if off+4 >= len(data): break
        results.append({"comp": BATTERY_COMP.get(data[off],"?"), "level": data[off+2], "state": CHARGE_STATE.get(data[off+3],"?")})
        off += 5
    return results

def parse_ear(data: bytes) -> dict:
    return {"primary": POD_STATUS.get(data[0],"?"), "secondary": POD_STATUS.get(data[1],"?")}

def parse_ble_prox(data: bytes) -> dict:
    if len(data) < 11 or data[0] != 0x07: raise ValueError("Not proximity")
    mid = (data[3]<<8)|data[4]
    return {"paired": data[2]==1, "model": BLE_MODELS.get(mid, f"0x{mid:04X}"),
            "color_byte": data[9], "conn_state": data[10]}

def parse_metadata(data: bytes) -> dict:
    strings = [s.decode('utf-8',errors='replace') for s in data.split(b'\x00') if s]
    fields = ["name","model_num","manufacturer","serial","firmware"]
    return {fields[i]: strings[i] for i in range(min(len(fields),len(strings)))}

class TestProtocol(unittest.TestCase):
    def test_parse_header(self):
        op, _ = parse_header(bytes.fromhex("040004000900 0D 02 00 00 00".replace(" ","")))
        self.assertEqual(op, 9)
    def test_bad_header(self):
        with self.assertRaises(ValueError): parse_header(bytes.fromhex("FFFFFFFF0900"))
    def test_too_short(self):
        with self.assertRaises(ValueError): parse_header(bytes(2))

class TestBattery(unittest.TestCase):
    def test_three_components(self):
        b = parse_battery(bytes.fromhex("03020164020104016301010801110201"))
        self.assertEqual(len(b), 3)
        self.assertEqual(b[0], {"comp":"Right","level":100,"state":"Discharging"})
        self.assertEqual(b[1], {"comp":"Left","level":99,"state":"Charging"})
        self.assertEqual(b[2], {"comp":"Case","level":17,"state":"Discharging"})

class TestNoiseControl(unittest.TestCase):
    def test_all_modes(self):
        for byte, name in NOISE_MODES.items():
            p = build_control(0x0D, byte)
            self.assertEqual(p[7], byte)
    def test_roundtrip(self):
        for mode_byte in [1,2,3,4]:
            pkt = build_control(0x0D, mode_byte)
            _, data = parse_header(pkt)
            self.assertEqual(data[0], 0x0D)
            self.assertEqual(data[1], mode_byte)

class TestEarDetection(unittest.TestCase):
    def test_both_in(self):
        self.assertEqual(parse_ear(bytes([0,0])), {"primary":"InEar","secondary":"InEar"})
    def test_one_out(self):
        self.assertEqual(parse_ear(bytes([0,1]))["secondary"], "OutOfEar")
    def test_case(self):
        self.assertEqual(parse_ear(bytes([2,2])), {"primary":"InCase","secondary":"InCase"})

class TestBLE(unittest.TestCase):
    def test_parse_pro(self):
        r = parse_ble_prox(bytes.fromhex("07120 10E20 62A7 B309 0204".replace(" ","")))
        self.assertTrue(r["paired"]); self.assertEqual(r["model"],"AirPodsPro")
    def test_all_models(self):
        for mid, name in BLE_MODELS.items():
            hi, lo = (mid>>8)&0xFF, mid&0xFF
            d = bytes([0x07,0x12,0x01,hi,lo,0x62,0xA7,0xB3,0x09,0x00,0x04])
            self.assertEqual(parse_ble_prox(d)["model"], name)
    def test_not_prox(self):
        with self.assertRaises(ValueError): parse_ble_prox(bytes.fromhex("08120 10E20 62A7 B309 0204".replace(" ","")))

class TestControlCommands(unittest.TestCase):
    def test_build(self):
        p = build_control(0x0D, 0x02)
        self.assertEqual(p, bytes.fromhex("040004000900 0D020000 00".replace(" ","")))
    def test_click_hold(self):
        p = build_control(0x16, 0x01, 0x05)
        self.assertEqual(p[6], 0x16); self.assertEqual(p[7], 1); self.assertEqual(p[8], 5)
    def test_rename(self):
        p = build_rename("MyPods")
        self.assertEqual(p[7], 6); self.assertEqual(p[9:15], b"MyPods")
    def test_rename_unicode(self):
        p = build_rename("Мои Pods")
        self.assertEqual(p[7], len("Мои Pods".encode('utf-8')))

class TestMetadata(unittest.TestCase):
    def test_parse(self):
        d = b"AirPods Pro\x00A3048\x00Apple Inc.\x00QXN123\x0061.1868\x00"
        r = parse_metadata(d)
        self.assertEqual(r["name"], "AirPods Pro")
        self.assertEqual(r["firmware"], "61.1868")

class TestConstants(unittest.TestCase):
    def test_handshake_len(self): self.assertEqual(len(HANDSHAKE), 16)
    def test_all_ctrl_ids(self): self.assertGreater(len(CTRL_IDS), 20)

if __name__ == "__main__":
    unittest.main()
