"""Optional Linux EGL/GLES3 qualification of Studio's actual graph shader pair."""
import ctypes as c
import json
import re
from pathlib import Path


def qualify():
    egl = c.CDLL('libEGL.so.1')
    gl = c.CDLL('libGLESv2.so.2')
    ptr, integer, string = c.c_void_p, c.c_int, c.c_char_p

    def fn(lib, name, result, *args):
        f = getattr(lib, name)
        f.restype, f.argtypes = result, args
        return f

    def call(name, *args):
        return fn(gl, 'gl' + name, None, *[type(x) if isinstance(x,c.c_float) else integer for x in args])(*args)

    def check(ok, step):
        if not ok:
            raise RuntimeError(step)

    def attrs(*values):
        return (integer * (len(values)+1))(*values, 0x3038)

    # EGL_EXT_platform_device avoids needing a display server or privileged device setup.
    address = fn(egl,'eglGetProcAddress',ptr,string)(b'eglQueryDevicesEXT')
    check(address,'EGL device enumeration unavailable')
    devices, count = (ptr * 16)(), integer()
    query = c.CFUNCTYPE(integer,integer,ptr,ptr)(address)
    check(query(16, devices, c.byref(count)) and count.value,'No EGL devices')
    display = fn(egl,'eglGetPlatformDisplay',ptr,integer,ptr,ptr)(0x313F,devices[0],None)
    check(fn(egl,'eglInitialize',integer,ptr,ptr,ptr)(display,None,None),'EGL initialization')
    try:
        config = ptr()
        options = attrs(0x3033,1,0x3040,0x40,0x3024,8,0x3023,8,0x3022,8)
        check(fn(egl,'eglChooseConfig',integer,ptr,ptr,ptr,integer,ptr)(display,options,c.byref(config),1,c.byref(count)) and count.value,'GLES3 config')
        context = fn(egl,'eglCreateContext',ptr,ptr,ptr,ptr,ptr)(display,config,None,attrs(0x3098,3))
        surface = fn(egl,'eglCreatePbufferSurface',ptr,ptr,ptr,ptr)(display,config,attrs(0x3057,32,0x3056,32))
        check(context and surface and fn(egl,'eglMakeCurrent',integer,ptr,ptr,ptr,ptr)(display,surface,surface,context),'Current context')
        renderer = fn(gl,'glGetString',string,integer)(0x1F01).decode()
        check(not re.search('llvmpipe|softpipe|swiftshader|software',renderer,re.I),'Software renderer')
        source = (Path(__file__).parent/'src/gpu.ts').read_text()
        program = fn(gl,'glCreateProgram',integer)()
        for kind, stage in [(0x8B31,'VERTEX'),(0x8B30,'FRAGMENT')]:
            match = re.search(r'attach\(gl\.'+stage+r'_SHADER,`([^`]+)`',source)
            check(match,'Missing shader')
            text = string(match.group(1).encode())
            shader = fn(gl,'glCreateShader',integer,integer)(kind)
            fn(gl,'glShaderSource',None,integer,integer,ptr,ptr)(shader,1,c.byref(text),None)
            call('CompileShader',shader);call('AttachShader',program,shader)
        call('LinkProgram',program)
        valid = integer()
        fn(gl,'glGetProgramiv',None,integer,integer,ptr)(program,0x8B82,c.byref(valid))
        check(valid.value,'Shader compilation or link')
        call('UseProgram',program);call('Viewport',0,0,32,32);call('Clear',0x4000)
        for key,value in [('pixelRatio',1),('radiusMax',10),('radiusScale',1)]:
            loc = fn(gl,'glGetUniformLocation',integer,integer,string)(program,key.encode())
            call('Uniform1f',loc,c.c_float(value))
        call('VertexAttrib4f',1,*map(c.c_float,[1,0,0,1]));call('VertexAttrib1f',2,c.c_float(6))
        call('DrawArrays',0,0,1)
        pixel=(c.c_ubyte*4)()
        fn(gl,'glReadPixels',None,integer,integer,integer,integer,integer,integer,ptr)(16,16,1,1,0x1908,0x1401,pixel)
        check(fn(gl,'glGetError',integer)()==0 and pixel[0]>200 and pixel[1]<10,'Hardware pixel check')
        return {'renderer':renderer,'api':'EGL / GLES3','graphShaderPixel':list(pixel)}
    finally:
        fn(egl,'eglMakeCurrent',integer,ptr,ptr,ptr,ptr)(display,None,None,None)
        fn(egl,'eglTerminate',integer,ptr)(display)


if __name__=='__main__':
    print(json.dumps(qualify()))
