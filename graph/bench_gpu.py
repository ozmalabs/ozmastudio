"""Optional deterministic EGL/GLES3 pan/zoom benchmark for Studio's graph shader."""
import ctypes as c
import json
import re
import statistics
import time
from pathlib import Path


def benchmark():
    egl = c.CDLL('libEGL.so.1')
    gl = c.CDLL('libGLESv2.so.2')
    ptr, integer, string = c.c_void_p, c.c_int, c.c_char_p

    def fn(lib, name, result, *args):
        f = getattr(lib, name)
        f.restype, f.argtypes = result, args
        return f

    def check(ok, step):
        if not ok:
            raise RuntimeError(step)

    def attrs(*values):
        return (integer * (len(values) + 1))(*values, 0x3038)

    address = fn(egl, 'eglGetProcAddress', ptr, string)(b'eglQueryDevicesEXT')
    check(address, 'EGL device enumeration unavailable')
    devices, count = (ptr * 16)(), integer()
    query = c.CFUNCTYPE(integer, integer, ptr, ptr)(address)
    check(query(16, devices, c.byref(count)) and count.value, 'No EGL devices')
    display = fn(egl, 'eglGetPlatformDisplay', ptr, integer, ptr, ptr)(0x313F, devices[0], None)
    check(fn(egl, 'eglInitialize', integer, ptr, ptr, ptr)(display, None, None), 'EGL initialization')
    try:
        config = ptr()
        check(fn(egl, 'eglChooseConfig', integer, ptr, ptr, ptr, integer, ptr)(display,
              attrs(0x3033, 1, 0x3040, 0x40, 0x3024, 8, 0x3023, 8, 0x3022, 8),
              c.byref(config), 1, c.byref(count)) and count.value, 'GLES3 config')
        context = fn(egl, 'eglCreateContext', ptr, ptr, ptr, ptr, ptr)(display, config, None, attrs(0x3098, 3))
        surface = fn(egl, 'eglCreatePbufferSurface', ptr, ptr, ptr, ptr)(display, config, attrs(0x3057, 800, 0x3056, 600))
        check(context and surface and fn(egl, 'eglMakeCurrent', integer, ptr, ptr, ptr, ptr)(display, surface, surface, context), 'Current context')

        get_string = fn(gl, 'glGetString', string, integer)
        renderer = get_string(0x1F01).decode()
        vendor = get_string(0x1F00).decode()
        version = get_string(0x1F02).decode()
        check(not re.search(r'llvmpipe|softpipe|swiftshader|software', renderer, re.I), 'Software renderer')
        source = (Path(__file__).parent / 'src/gpu.ts').read_text()
        program = fn(gl, 'glCreateProgram', integer)()
        for kind, stage in ((0x8B31, 'VERTEX'), (0x8B30, 'FRAGMENT')):
            match = re.search(r'attach\(gl\.' + stage + r'_SHADER,`([^`]+)`', source)
            check(match, 'Missing ' + stage + ' shader in src/gpu.ts')
            shader = fn(gl, 'glCreateShader', integer, integer)(kind)
            text = string(match.group(1).encode())
            fn(gl, 'glShaderSource', None, integer, integer, ptr, ptr)(shader, 1, c.byref(text), None)
            fn(gl, 'glCompileShader', None, integer)(shader)
            fn(gl, 'glAttachShader', None, integer, integer)(program, shader)
        fn(gl, 'glLinkProgram', None, integer)(program)
        valid = integer()
        fn(gl, 'glGetProgramiv', None, integer, integer, ptr)(program, 0x8B82, c.byref(valid))
        check(valid.value, 'Studio graph shader compilation or link')

        # Seven floats per node match gpu.ts: clip position, RGBA tint, diameter.
        count_nodes = 10_000
        data = (c.c_float * (count_nodes * 7))()
        for i in range(count_nodes):
            x = ((i * 73) % 997) / 997 * 1.8 - .9
            y = ((i * 151) % 991) / 991 * 1.8 - .9
            j = i * 7
            data[j:j+7] = (x, y, .15 + (i % 5) * .12, .55, .9, 1., 3. + (i % 4))
        # glGenBuffers writes through an output pointer; retain the generated name.
        buffer_id = integer()
        fn(gl, 'glGenBuffers', None, integer, ptr)(1, c.byref(buffer_id))
        use = fn(gl, 'glUseProgram', None, integer)
        bind = fn(gl, 'glBindBuffer', None, integer, integer)
        bind(0x8892, buffer_id.value)
        fn(gl, 'glBufferData', None, integer, c.c_ssize_t, ptr, integer)(0x8892, c.sizeof(data), data, 0x88E8)
        for index, size, offset in ((0, 2, 0), (1, 4, 8), (2, 1, 24)):
            fn(gl, 'glEnableVertexAttribArray', None, integer)(index)
            fn(gl, 'glVertexAttribPointer', None, integer, integer, integer, integer, integer, ptr)(index, size, 0x1406, 0, 28, c.c_void_p(offset))
        uniform1f = fn(gl, 'glUniform1f', None, integer, c.c_float)
        uniform2f = fn(gl, 'glUniform2f', None, integer, c.c_float, c.c_float)
        location = fn(gl, 'glGetUniformLocation', integer, integer, string)
        use(program)
        fn(gl, 'glViewport', None, integer, integer, integer, integer)(0, 0, 800, 600)
        fn(gl, 'glEnable', None, integer)(0x0BE2)
        fn(gl, 'glBlendFunc', None, integer, integer)(1, 0x0303)
        uniform1f(location(program, b'radiusScale'), c.c_float(1))
        uniform1f(location(program, b'pixelRatio'), c.c_float(1))
        uniform1f(location(program, b'radiusMax'), c.c_float(10))
        fn(gl, 'glUniform1i', None, integer, integer)(location(program, b'tile'), 0)
        clear = fn(gl, 'glClear', None, integer)
        clear_color = fn(gl, 'glClearColor', None, c.c_float, c.c_float, c.c_float, c.c_float)
        draw = fn(gl, 'glDrawArrays', None, integer, integer, integer)
        finish = fn(gl, 'glFinish', None)
        samples = []
        for frame in range(60):
            started = time.perf_counter_ns()
            clear_color(0., 0., 0., 0.)
            clear(0x4000)
            zoom = 1.0 + (frame % 15) * .008
            pan_x = ((frame % 12) - 6) * .001
            pan_y = (((frame * 7) % 12) - 6) * .001
            uniform2f(location(program, b'cameraScale'), c.c_float(zoom), c.c_float(zoom))
            uniform2f(location(program, b'cameraOffset'), c.c_float(pan_x), c.c_float(pan_y))
            draw(0, 0, count_nodes)
            finish()
            samples.append((time.perf_counter_ns() - started) / 1e6)
        pixel = (c.c_ubyte * 4)()
        fn(gl, 'glReadPixels', None, integer, integer, integer, integer, integer, integer, ptr)(400, 300, 1, 1, 0x1908, 0x1401, pixel)
        check(fn(gl, 'glGetError', integer)() == 0 and any(pixel), 'Rendered pixel check failed')
        ordered = sorted(samples)
        return {'api': 'EGL / GLES3', 'vendor': vendor, 'renderer': renderer, 'version': version,
                'nodes': count_nodes, 'frames': len(samples), 'pixel': list(pixel),
                'medianMs': round(statistics.median(samples), 3), 'p95Ms': round(ordered[56], 3)}
    finally:
        fn(egl, 'eglMakeCurrent', integer, ptr, ptr, ptr, ptr)(display, None, None, None)
        fn(egl, 'eglTerminate', integer, ptr)(display)


if __name__ == '__main__':
    print(json.dumps(benchmark()))
