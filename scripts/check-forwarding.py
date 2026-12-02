#!/usr/bin/env python3
"""Optional real uinput forwarding regression. Needs python-evdev and uinput ACL.
EVSIEVE=/path/to/evsieve python3 scripts/check-forwarding.py
Creates a temporary generic test device; never grabs a physical controller.
"""
import os, select, subprocess, tempfile, time
from pathlib import Path
from evdev import UInput, InputDevice, ecodes as e, list_devices

def until(check):
    end=time.monotonic()+5
    while time.monotonic()<end:
        value=check()
        if value: return value
        time.sleep(.025)
    raise AssertionError('Timed out waiting for forwarding')

with tempfile.TemporaryDirectory() as temporary, UInput({e.EV_KEY:[e.BTN_SOUTH,e.BTN_EAST,e.BTN_TL,e.BTN_TR,e.BTN_MODE],e.EV_FF:[e.FF_RUMBLE]}, name='Console-Forwarding-Test-Source') as source:
    marker=Path(temporary)/'home'
    name='Console-Forwarding-Test-Output'
    process=subprocess.Popen([os.environ.get('EVSIEVE','evsieve'),'--input',source.device.path,'grab','persist=exit','--hook','btn:mode',f'exec-shell=touch {marker}','--withhold','--block','ff','--output',f'name={name}'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    try:
        def output():
            for path in list_devices():
                device=InputDevice(path)
                if device.name==name: return device
                device.close()
        pad=until(output)
        assert e.EV_FF not in pad.capabilities(), 'Unsupported force feedback advertised'
        for code in (e.BTN_TL,e.BTN_TR,e.BTN_SOUTH,e.BTN_MODE):
            source.write(e.EV_KEY,code,1); source.syn()
            source.write(e.EV_KEY,code,0); source.syn()
        until(marker.exists)
        received=[]
        end=time.monotonic()+.5
        while time.monotonic()<end:
            if select.select([pad.fd],[],[],.05)[0]:
                received.extend((x.code,x.value) for x in pad.read() if x.type==e.EV_KEY)
        assert received==[(c,v) for c in (e.BTN_TL,e.BTN_TR,e.BTN_SOUTH) for v in (1,0)], received
        pad.close(); source.close()
        assert process.wait(timeout=5)==0, 'Disconnected input did not exit for systemd restart'
        print('PASS: real uinput forwarding, shoulders/Cross preserved, PS intercepted only, FF absent, clean disconnect')
    finally:
        if process.poll() is None: process.terminate(); process.wait(timeout=5)
