"""Observe HTTP ownership and check each persistent-connection response."""
import json
import os
from pathlib import Path
import re
import signal
import socket
import subprocess
import time

from http_load import REQUEST, response_ok
from nested_resource_counts import COUNTERS, MEMORY, instrument_runtime

ROOT = Path(__file__).resolve().parent.parent


def http_observer(source):
    source = instrument_runtime(source)
    declarations = '\nstatic size_t resource_initial_live;\n'
    source = source.replace('typedef uint64_t V;', 'typedef uint64_t V;' + declarations, 1)
    start = source.index('static void *fwp_main_thread(void *arg) {')
    prefix, main = source[:start], source[start:]
    marker = '    fwp_init_consts();\n'
    assert main.count(marker) == 1
    main = main.replace(marker, marker + '    resource_initial_live = fwp_heap.live;\n', 1)
    marker = '    /* Ownership observation point: before runtime teardown. */\n'
    assert main.count(marker) == 1
    fields = ','.join(f'\\"{key}\\":%llu' for key in (*COUNTERS, *MEMORY))
    values = ['observed_' + key for key in COUNTERS] + ['resource_initial_live', 'fwp_heap.live', 'fwp_heap.peak']
    report = (f'    fprintf(stderr, "FWP_HTTP_TOTAL {{{fields}}}\\n", '
              + ', '.join('(unsigned long long)' + value for value in values) + ');\n'
              '    if (fwp_heap.live != resource_initial_live || fwp_cleanups || fwp_tasks_active) abort();\n')
    return prefix + main.replace(marker, marker + report, 1)


def http_run(binary, folder, requests, env, *, timing=False):
    """One persistent connection, exact validated replies, then graceful shutdown.

    By default this is an operation census. Optional timing records startup,
    the validated loop (including response-file writes), shutdown, and the
    child's wait4 peak RSS separately. Save all responses even on failure.
    """
    folder.mkdir()
    environment = env | {'FWP_ADDR': '127.0.0.1:0'}
    (folder / 'request.bin').write_bytes(REQUEST)
    with (folder / 'stdout').open('wb') as out, (folder / 'stderr').open('wb') as err:
        started = time.perf_counter_ns()
        child = subprocess.Popen([binary], cwd=ROOT, env=environment, stdout=out, stderr=err)
        result = dict(command=[str(binary)], requests=requests, responses=0, status=None)
        try:
            deadline = time.monotonic() + 15
            while True:
                text = (folder / 'stderr').read_text()
                address = re.search(r'listening on http://127\.0\.0\.1:(\d+)', text)
                if address:
                    break
                assert child.poll() is None, text
                assert time.monotonic() < deadline, 'HTTP startup timed out'
                time.sleep(.02)
            with socket.create_connection(('127.0.0.1', int(address[1])), timeout=5) as connection:
                pending = b''
                loop_started = time.perf_counter_ns()
                for index in range(requests):
                    connection.sendall(REQUEST)
                    while b'\r\n\r\n' not in pending:
                        chunk = connection.recv(8192)
                        assert chunk, 'closed before response header'
                        pending += chunk
                        assert len(pending) < 16384
                    header, _, body = pending.partition(b'\r\n\r\n')
                    length, = re.findall(rb'(?im)^content-length:\s*(\d+)\r?$', header)
                    size = int(length)
                    assert size < 8192
                    while len(body) < size:
                        chunk = connection.recv(8192)
                        assert chunk, 'closed before response body'
                        body += chunk
                    wire = header + b'\r\n\r\n' + body[:size]
                    (folder / f'response-{index}.bin').write_bytes(wire)
                    assert response_ok(wire)
                    result['responses'] += 1
                    pending = body[size:]
                assert not pending
                loop_finished = time.perf_counter_ns()
            child.send_signal(signal.SIGTERM)
            if timing:
                deadline = time.monotonic() + 15
                while True:
                    pid, status, usage = os.wait4(child.pid, os.WNOHANG)
                    if pid:
                        child.returncode = os.waitstatus_to_exitcode(status)
                        break
                    assert time.monotonic() < deadline, 'HTTP shutdown timed out'
                    time.sleep(.001)
                result.update(startupNs=loop_started - started,
                              loopNs=loop_finished - loop_started,
                              shutdownNs=time.perf_counter_ns() - loop_finished,
                              maxRssKiB=usage.ru_maxrss)
                result['status'] = child.returncode
            else:
                result['status'] = child.wait(timeout=15)
            assert result['status'] == 0
        finally:
            if child.poll() is None:
                child.kill()
            child.wait()
            (folder / 'command.json').write_text(json.dumps(result, indent=2) + '\n')
    text = (folder / 'stderr').read_text()
    assert 'stopped\n' in text and not (folder / 'stdout').read_bytes()
    return text
