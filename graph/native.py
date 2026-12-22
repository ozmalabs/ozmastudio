#!/usr/bin/env python3
"""Render an admitted graph snapshot to a PPM using a headless EGL/GLES3 context."""
import ctypes as c
from contextlib import contextmanager
import os
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from terminal import read_snapshot

W, H = 640, 480


@contextmanager
def renderer():
    """One thread-owned EGL surface and shader pair for a sequence of frames."""
    egl, gl = c.CDLL('libEGL.so.1'), c.CDLL('libGLESv2.so.2')
    P, I, S = c.c_void_p, c.c_int, c.c_char_p

    def fn(lib, name, result, *args):
        f = getattr(lib, name); f.restype, f.argtypes = result, args
        return f

    def call(name, *args):
        return fn(gl, 'gl' + name, None, *[type(x) if isinstance(x, c.c_float) else I for x in args])(*args)

    def attrs(*values): return (I * (len(values) + 1))(*values, 0x3038)
    def check(ok, message):
        if not ok: raise RuntimeError(message)

    address = fn(egl, 'eglGetProcAddress', P, S)(b'eglQueryDevicesEXT')
    check(address, 'EGL device enumeration unavailable')
    devices, count = (P * 16)(), I()
    query = c.CFUNCTYPE(I, I, P, P)(address)
    check(query(16, devices, c.byref(count)) and count.value, 'No EGL devices')
    display = fn(egl, 'eglGetPlatformDisplay', P, I, P, P)(0x313F, devices[0], None)
    check(fn(egl, 'eglInitialize', I, P, P, P)(display, None, None), 'EGL initialization')
    context = surface = None
    try:
        config, n = P(), I()
        check(fn(egl, 'eglChooseConfig', I, P, P, P, I, P)(display, attrs(0x3033, 1, 0x3040, 0x40, 0x3024, 8, 0x3023, 8, 0x3022, 8), c.byref(config), 1, c.byref(n)) and n.value, 'GLES3 config')
        context = fn(egl, 'eglCreateContext', P, P, P, P, P)(display, config, None, attrs(0x3098, 3))
        surface = fn(egl, 'eglCreatePbufferSurface', P, P, P, P)(display, config, attrs(0x3057, W, 0x3056, H))
        check(context and surface and fn(egl, 'eglMakeCurrent', I, P, P, P, P)(display, surface, surface, context), 'EGL context')
        # Compact shader pair: lines for edges, round point sprites for nodes.
        vs = b'#version 300 es\nlayout(location=0) in vec2 p; uniform float size; void main(){gl_Position=vec4(p,0.,1.);gl_PointSize=size;}'
        fs = b'#version 300 es\nprecision mediump float; uniform vec4 color; out vec4 o; void main(){o=color;}'
        # Use separate programs: the node fragment shader clips point corners.
        fsnode = b'#version 300 es\nprecision mediump float; uniform vec4 color; out vec4 o; void main(){vec2 d=gl_PointCoord-vec2(.5);if(dot(d,d)>.25)discard;o=color;}'
        def program(fragment):
            prog = fn(gl, 'glCreateProgram', I)()
            for typ, src in ((0x8B31, vs), (0x8B30, fragment)):
                sh=fn(gl,'glCreateShader',I,I)(typ); text=S(src)
                fn(gl,'glShaderSource',None,I,I,P,P)(sh,1,c.byref(text),None); call('CompileShader',sh); call('AttachShader',prog,sh)
            call('LinkProgram',prog); valid=I(); fn(gl,'glGetProgramiv',None,I,I,P)(prog,0x8B82,c.byref(valid)); check(valid.value,'GLES shader link')
            return prog
        edgeprog, nodeprog = program(fs), program(fsnode)
        buffer=I()
        fn(gl,'glGenBuffers',None,I,P)(1,c.byref(buffer))
        call('BindBuffer',0x8892,buffer.value)
        def draw(prog, data, mode, color, size):
            call('UseProgram',prog); call('Uniform4f',fn(gl,'glGetUniformLocation',I,I,S)(prog,b'color'),*map(c.c_float,color)); call('Uniform1f',fn(gl,'glGetUniformLocation',I,I,S)(prog,b'size'),c.c_float(size))
            buf=(c.c_float*len(data))(*data)
            fn(gl,'glBufferData',None,I,c.c_ssize_t,P,I)(0x8892,c.sizeof(buf),buf,0x88E0)
            fn(gl,'glVertexAttribPointer',None,I,I,I,I,I,P)(0,2,0x1406,0,0,None)
            call('EnableVertexAttribArray',0); call('DrawArrays',mode,0,len(data)//2)
        call('Viewport',0,0,W,H); call('ClearColor',c.c_float(.035),c.c_float(.055),c.c_float(.09),c.c_float(1))
        pixels=(c.c_ubyte*(W*H*4))()
        rgb=bytearray(W*H*3)
        def frame(snapshot, camera=(1.,0.,0.)):
            import math
            nodes=snapshot['graph']['nodes']; index={n['id']:i for i,n in enumerate(nodes)}
            positions=[]
            zoom,pan_x,pan_y=camera
            for i in range(len(nodes)):
                a=2*math.pi*i/len(nodes)
                positions.append((pan_x+.78*zoom*math.cos(a),pan_y+.78*zoom*math.sin(a)))
            edges=[]
            for e in snapshot['graph']['edges']:
                edges.extend((*positions[index[e['source']]],*positions[index[e['target']]]))
            call('Clear',0x4000)
            if edges: draw(edgeprog,edges,1,(.25,.38,.48,1),1)
            if positions: draw(nodeprog,[v for p in positions for v in p],0,(.2,.85,.72,1),14)
            fn(gl,'glReadPixels',None,I,I,I,I,I,I,P)(0,0,W,H,0x1908,0x1401,pixels)
            check(fn(gl,'glGetError',I)()==0,'GLES rendering failed')
            raw=bytes(pixels)
            for y in range(H-1,-1,-1):
                start=y*W*4
                dest=(H-1-y)*W*3
                for channel in range(3):
                    rgb[dest+channel:dest+W*3:3]=raw[start+channel:start+W*4:4]
            return f'P6\n{W} {H}\n255\n'.encode() + rgb
        yield frame
    finally:
        fn(egl,'eglMakeCurrent',I,P,P,P,P)(display,None,None,None)
        if surface: fn(egl,'eglDestroySurface',I,P,P)(display,surface)
        if context: fn(egl,'eglDestroyContext',I,P,P)(display,context)
        fn(egl,'eglTerminate',I,P)(display)


def render_bytes(snapshot, camera=(1.,0.,0.)):
    with renderer() as frame:
        return frame(snapshot,camera)

def render(snapshot, output):
    data = render_bytes(snapshot)
    fd = os.open(output, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    with os.fdopen(fd, 'wb') as f:
        f.write(data)


def main():
    if len(sys.argv)!=3:
        print('usage: python3 native.py snapshot.json output.ppm',file=sys.stderr); return 2
    try: render(read_snapshot(sys.argv[1]),sys.argv[2]); return 0
    except OSError as exc:
        print('native: libEGL.so or libGLESv2.so unavailable' if 'libEGL.so' in str(exc) or 'libGLESv2.so' in str(exc) else 'native: file unavailable', file=sys.stderr)
        return 1
    except RuntimeError as exc: print(f'native: {exc}',file=sys.stderr); return 1
    except Exception: print('native: invalid snapshot',file=sys.stderr); return 1

if __name__=='__main__': sys.exit(main())
