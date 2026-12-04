# Code Signing Guide for Audio Guardian Rust

## Overview

Code signing is required to prevent Windows SmartScreen from blocking the
Audio Guardian Rust executable when users download and run it. Without a valid
code signature, Windows will show a "Windows protected your PC" warning,
deterring users from installing the application.

## Requirements

### Code Signing Certificate

To sign Windows executables, you need a code signing certificate from a
trusted Certificate Authority (CA). Options include:

- **DigiCert** - Standard Code Signing Certificate (~$299/year)
- **Sectigo** (formerly Comodo) - Code Signing Certificate (~$99/year)
- **GlobalSign** - Code Signing Certificate (~$299/year)

The certificate must be issued to the legal entity (individual or organization)
publishing the software.

### Hardware Security Module (HSM)

Modern code signing certificates require hardware storage (e.g., YubiKey,
eToken, or cloud HSM like Azure Key Vault). The private key cannot be exported
from the hardware device.

## Code Signing Process

### Option 1: Sign with signtool.exe (Windows SDK)

```bash
# Sign the executable
signtool sign /f certificate.pfx /p <password> /t http://timestamp.digicert.com /fd SHA256 "audio-auto-mute-rust.exe"

# Verify the signature
signtool verify /v "audio-auto-mute-rust.exe"
```

### Option 2: Sign with Azure Key Vault

If using Azure Key Vault for certificate storage:

```bash
# Install Azure Key Vault signing provider
# Then:
signtool sign /kvu <key-vault-name> /ku <key-name> /t http://timestamp.digicert.com /fd SHA256 "audio-auto-mute-rust.exe"
```

### Option 3: Sign with Inno Setup (ISCC)

Inno Setup supports code signing during compilation:

```ini
[Setup]
SignTool="C:\Program Files (x86)\Windows Kits\10\bin\<arch>\signtool.exe"
SignCommand="$(SignTool) sign /f $(CertificateFile) /p $(CertificatePassword) /t http://timestamp.digicert.com /fd SHA256 ""$f"""
```

## CI/CD Integration

Add code signing to the release workflow in `.github/workflows/ci.yml`:

```yaml
- name: Code Sign
  run: |
    $cert = Get-Content -Raw ${{ secrets.CODE_SIGNING_CERT_PATH }}
    $cert | Out-File -FilePath certificate.pfx -Encoding Byte
    signtool sign /f certificate.pfx /p ${{ secrets.CODE_SIGNING_PASSWORD }} /t http://timestamp.digicert.com /fd SHA256 target/release/audio-auto-mute-rust.exe
    signtool verify /v target/release/audio-auto-mute-rust.exe
  env:
    CODE_SIGNING_CERT_PATH: ${{ secrets.CODE_SIGNING_CERT_PATH }}
    CODE_SIGNING_PASSWORD: ${{ secrets.CODE_SIGNING_PASSWORD }}
```

## Cost Estimates (as of 2024)

| Provider | Certificate Type | Price (1 year) |
|----------|-----------------|----------------|
| Sectigo | Code Signing | ~$99 |
| DigiCert | Code Signing | ~$299 |
| GlobalSign | Code Signing | ~$299 |

HSM/YubiKey storage: ~$50-100 one-time

## Alternatives

If code signing is not feasible:

1. **Microsoft Store** - Publish through Microsoft Store which handles signing
2. **SmartScreen whitelist** - Build reputation over time with downloads
3. **User education** - Document how to bypass SmartScreen (not recommended for new users)

## References

- [Microsoft Code Signing Best Practices](https://learn.microsoft.com/en-us/windows/win32/seccodepolicies/code-signing-best-practices)
- [Windows Authenticode](https://learn.microsoft.com/en-us/windows/win32/seccodepolicies/authenticodesigning)
- [Inno Setup Code Signing](https://jrsoftware.org/ishelp/index.php?topic=setup_signtool)
