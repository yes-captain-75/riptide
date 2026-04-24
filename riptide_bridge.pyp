"""
Riptide — Cinema 4D HTTP bridge. Place under plugins/Keyframe or Die/riptide_bridge/
"""

SCRIPT_VERSION = "v0.1.0"
PLUGIN_ID = 1057772
PLUGIN_NAME = "Riptide Bridge"

import c4d
import json
import os
import socket
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from urllib.parse import urlparse

WEB_UI_HOST = "127.0.0.1"
PORT_RANGE = [8773, 8774, 8775, 8776, 8777, 8778, 8779, 8780]


class SimpleBridge:
    def __init__(self):
        self.server = None
        self.port = None
        self.running = False

    def find_free_port(self):
        for port in PORT_RANGE:
            try:
                s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
                s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                s.bind((WEB_UI_HOST, port))
                s.close()
                return port
            except OSError:
                continue
        return None

    def start_server(self):
        print(f"[Riptide] Starting bridge {SCRIPT_VERSION}...")
        self.port = self.find_free_port()
        if not self.port:
            print("[Riptide] No free port in range. Close other Riptide instances.")
            return False
        try:
            bridge_ref = self

            def handler_factory(*args, **kwargs):
                return BridgeHandler(bridge_ref, *args, **kwargs)

            self.server = HTTPServer((WEB_UI_HOST, self.port), handler_factory)
            self.server.socket.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            t = threading.Thread(target=self.server.serve_forever)
            t.daemon = True
            t.start()
            self.running = True
            print(f"[Riptide] Bridge running on port {self.port}")
            return True
        except Exception as e:
            print(f"[Riptide] Bridge failed: {e}")
            return False

    def stop(self):
        if self.server and self.running:
            try:
                self.server.shutdown()
                self.server.server_close()
            except Exception:
                pass
            self.running = False
            print("[Riptide] Bridge stopped.")


class BridgeHandler(BaseHTTPRequestHandler):
    def __init__(self, bridge, *args, **kwargs):
        self.bridge = bridge
        super().__init__(*args, **kwargs)

    def log_message(self, format, *args):
        pass

    def json_response(self, data, code=200):
        body = json.dumps(data).encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type")
        self.end_headers()
        self.wfile.write(body)

    def do_OPTIONS(self):
        self.send_response(200)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type")
        self.end_headers()

    def do_GET(self):
        path = urlparse(self.path).path
        try:
            if path == "/api/status":
                self.json_response(
                    {
                        "ok": True,
                        "plugin": PLUGIN_NAME,
                        "version": SCRIPT_VERSION,
                        "port": self.bridge.port,
                        "c4d_connected": True,
                    }
                )
            elif path == "/api/version":
                self.json_response({"version": SCRIPT_VERSION})
            else:
                self.send_error(404)
        except Exception as e:
            print(f"[Riptide] GET error: {e}")
            self.send_error(500)

    def do_POST(self):
        path = urlparse(self.path).path
        try:
            content_length = int(self.headers.get("Content-Length", 0))
            data = {}
            if content_length > 0:
                try:
                    data = json.loads(self.rfile.read(content_length).decode("utf-8"))
                except Exception:
                    pass

            if path == "/api/apply-ocean":
                height_path = data.get("height_path", "")
                normal_path = data.get("normal_path", "")
                patch_size = float(data.get("patch_size", 400.0))
                ok, err = apply_ocean_to_scene(height_path, normal_path, patch_size)
                self.json_response({"success": ok, "error": err})
            else:
                self.send_error(404)
        except Exception as e:
            print(f"[Riptide] POST error: {e}")
            self.json_response({"success": False, "error": str(e)})


def apply_ocean_to_scene(height_path, normal_path, patch_size):
    try:
        doc = c4d.documents.GetActiveDocument()
        if not doc:
            return False, "No active document"

        if height_path and not os.path.isfile(height_path):
            return False, f"Height file not found: {height_path}"
        if normal_path and not os.path.isfile(normal_path):
            return False, f"Normal file not found: {normal_path}"

        plane = c4d.BaseObject(c4d.Oplane)
        plane.SetName("Riptide Ocean")
        plane[c4d.PRIM_PLANE_WIDTH] = patch_size
        plane[c4d.PRIM_PLANE_HEIGHT] = patch_size
        try:
            plane[c4d.PRIM_PLANE_SUBWIDTH] = 256
            plane[c4d.PRIM_PLANE_SUBHEIGHT] = 256
        except Exception:
            pass

        doc.InsertObject(plane)

        mat = c4d.BaseMaterial()
        mat.SetName("Riptide Ocean")

        if normal_path:
            col_shd = c4d.BaseShader(c4d.Xbitmap)
            col_shd[c4d.BITMAPSHADER_FILENAME] = normal_path
            mat.InsertShader(col_shd)
            mat[c4d.MATERIAL_COLOR_SHADER] = col_shd

        if height_path:
            disp_shd = c4d.BaseShader(c4d.Xbitmap)
            disp_shd[c4d.BITMAPSHADER_FILENAME] = height_path
            mat.InsertShader(disp_shd)
            try:
                mat[c4d.MATERIAL_DISPLACEMENT_SHADER] = disp_shd
                mat[c4d.MATERIAL_DISPLACEMENT_STRENGTH] = 50.0
            except Exception:
                pass

        mat.Message(c4d.MSG_UPDATE)
        doc.InsertMaterial(mat)

        tex_tag = c4d.BaseTag(c4d.Ttexture)
        tex_tag[c4d.TEXTURETAG_MATERIAL] = mat
        plane.InsertTag(tex_tag)

        c4d.EventAdd()
        return True, None
    except Exception as e:
        return False, str(e)


_bridge = None
try:
    _bridge = SimpleBridge()
    _bridge.start_server()
except Exception as e:
    print(f"[Riptide] Failed to start bridge on load: {e}")


class RiptideBridgePlugin(c4d.plugins.MessageData):
    def CoreMessage(self, id, bc):
        if id == c4d.C4DPL_ENDACTIVITY:
            if _bridge and _bridge.running:
                _bridge.stop()
        return True


if __name__ == "__main__":
    c4d.plugins.RegisterMessagePlugin(
        id=PLUGIN_ID,
        str=PLUGIN_NAME,
        info=0,
        dat=RiptideBridgePlugin(),
    )
