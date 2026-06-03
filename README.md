# ORCAClock
This is a desk clock application for the [Init Proxmobil3](https://kevin.wallace.seattle.wa.us/pm3/)
ORCA card readers.

![Picture of the PM3 running the desk clock](image.png)

## Compiling
To compile for the PM3, run the following:
```bash
RUSTFLAGS='-C target-feature=+crt-static' cross build --release --target armv7-unknown-linux-gnueabihf --no-default-features --features framebuffer
```

## Running
You can run the following to copy the `orcaclock` binary to `/init`, which as far as I know is the only
writeable volume by default.
```bash
scp -O target/armv7-unknown-linux-gnueabihf/release/orcaclock root@<PM3_IP_ADDRESS>:/init/
```

Then on the PM3, you can run `chmod +x /init/orcaclock` to allow execution and `/init/orcaclock` to start the clock.

I'll add some way to make it auto-run on startup later.