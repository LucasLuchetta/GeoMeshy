"""Hardware diagnosis. CPU-only is a hard requirement of this lab."""

import json
import platform
import sys

import psutil


def cpu_name() -> str:
    try:
        import winreg

        k = winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0")
        return winreg.QueryValueEx(k, "ProcessorNameString")[0].strip()
    except Exception:  # noqa: BLE001 - non-Windows or restricted registry
        return platform.processor()


def diagnose() -> dict:
    vm = psutil.virtual_memory()
    info = {
        "platform": platform.platform(),
        "machine": platform.machine(),
        "python": sys.version.split()[0],
        "cpu": platform.processor(),
        "cpu_name": cpu_name(),
        "cores_physical": psutil.cpu_count(logical=False),
        "cores_logical": psutil.cpu_count(logical=True),
        "ram_total_gb": round(vm.total / 2**30, 2),
        "ram_available_gb": round(vm.available / 2**30, 2),
    }
    try:
        import torch

        info.update(
            torch=torch.__version__,
            cuda_available=bool(torch.cuda.is_available()),
            torch_threads=torch.get_num_threads(),
            mkldnn=bool(torch.backends.mkldnn.is_available()),
        )
    except ImportError:
        info["torch"] = None
    info["device_used"] = "cpu"  # CUDA is never used by the lab, even if present.
    return info


if __name__ == "__main__":
    print(json.dumps(diagnose(), indent=2))
