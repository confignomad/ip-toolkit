The first Rust release of IP Toolkit (alpha): nine small IPv4, IPv6, BGP and OSPF tools in one window. It replaces the Python version, which is no longer supported.

**New since the Python version**
- **BGP ASN Converter:** asplain, asdot and asdot+, and what a number is reserved for
- **OSPF Area Converter:** decimal and dotted area IDs
- One program file, with no Python or other runtime to install
- Its own app icon

**Windows:** download `ip-toolkit.exe` and run it. It isn't code-signed, so SmartScreen may warn about an unrecognized app the first time: choose **More info > Run anyway**.

**Linux (64-bit Intel/AMD):** you need a desktop with OpenGL, and glibc 2.35 or newer (Ubuntu 22.04, Debian 12 or later). Make the file executable, then run it:

```bash
chmod +x ip-toolkit-linux
./ip-toolkit-linux
```

Both files are built by GitHub Actions from the source at this tag.
