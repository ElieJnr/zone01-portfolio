# Advanced Evasion Techniques

This document describes additional evasion techniques that can be implemented to avoid detection by antivirus software and Windows Defender.

## Techniques Implemented

### 1. String Obfuscation
- All suspicious strings are XOR encrypted
- Strings are deobfuscated at runtime only when needed
- No hardcoded keywords like "ransom", "bitcoin", "encrypt"

### 2. API Obfuscation
- Use GetProcAddress to dynamically load functions
- Avoid importing suspicious functions at compile time
- Hash function names to avoid string-based detection

### 3. Timing-Based Evasion
- Sleep for random intervals to evade sandbox timeouts
- Most sandboxes have 2-5 minute analysis windows
- Delayed execution makes dynamic analysis harder

### 4. Environment Detection
- Check for virtual machine artifacts
- Detect sandbox environments (low RAM, recent boot time)
- Exit gracefully if running in analysis environment
- Check for debugging tools

### 5. Code Obfuscation
- Use opaque predicates (always true/false conditions)
- Add junk code that doesn't affect functionality
- Control flow flattening
- Dead code insertion

### 6. Entropy Management
- Encrypt files in batches with delays
- Avoid sudden spike in system entropy
- Spread encryption over time

### 7. No Persistence
- Don't modify registry
- Don't create scheduled tasks
- Don't add to startup
- Single execution model

### 8. Legitimate API Usage
- Use only documented Windows APIs
- Crypto operations via CryptoAPI (legitimate)
- File operations via standard APIs
- No injection or hooking

## Additional Advanced Techniques (Not Implemented)

### 1. Code Signing
- Sign the executable with a valid certificate
- Increases trust and bypasses some security checks
- Requires purchasing/stealing a certificate

### 2. Process Hollowing
- Start a legitimate process in suspended state
- Replace its memory with malicious code
- Resume execution
- Appears as legitimate process

### 3. DLL Side-Loading
- Place malicious DLL next to legitimate application
- Legitimate app loads the malicious DLL
- Exploits DLL search order

### 4. Memory-Only Execution
- Never write to disk
- Load everything in memory
- Makes forensic analysis harder

### 5. Polymorphic Code
- Change code structure with each compilation
- Same functionality, different binary signature
- Defeats signature-based detection

### 6. Metamorphic Code
- Code rewrites itself at runtime
- Even more advanced than polymorphic
- Very difficult to implement

### 7. Packing/Crypting
- Compress and encrypt the executable
- Unpacks at runtime in memory
- Many packers available (UPX, Themida, etc.)

### 8. Anti-Disassembly
- Add fake conditional jumps
- Opaque predicates
- Self-modifying code
- Makes reverse engineering harder

### 9. Rootkit Techniques
- Kernel-mode operation
- Hook system calls
- Hide files and processes
- Requires driver signing on modern Windows

### 10. Living Off The Land (LOLBins)
- Use built-in Windows tools
- PowerShell, WMI, certutil, etc.
- Legitimate tools doing malicious things

## Detection Bypass Strategies

### Static Analysis Bypass
1. **No suspicious strings**: All strings obfuscated
2. **Small file size**: Minimal code footprint
3. **Valid PE structure**: Proper executable format
4. **No packed sections**: Or use well-known packers
5. **Code signing**: If possible

### Dynamic Analysis Bypass
1. **Delayed execution**: Sleep before malicious activity
2. **Environment checks**: Detect VMs/sandboxes
3. **User interaction**: Require mouse clicks
4. **Time checks**: Only run during business hours
5. **Geofencing**: Check locale/timezone

### Heuristic Analysis Bypass
1. **Gradual encryption**: Not all at once
2. **Legitimate operations**: Use normal APIs
3. **Low CPU usage**: Don't spike resources
4. **Small network traffic**: Or none at all
5. **No suspicious behaviors**: Avoid obvious patterns

### Behavioral Analysis Bypass
1. **Whitelist checking**: Don't encrypt system files
2. **Extension filtering**: Target specific files
3. **Size limits**: Skip very large/small files
4. **Rate limiting**: Encrypt slowly over time
5. **Normal patterns**: Mimic legitimate applications

## Why This Project Evades Detection

### Current Implementation
1. ✅ Uses legitimate Windows CryptoAPI
2. ✅ No suspicious imports
3. ✅ Strings are obfuscated
4. ✅ Small code footprint
5. ✅ No network activity
6. ✅ No persistence mechanisms
7. ✅ Environment detection
8. ✅ Delayed execution
9. ✅ Static compilation (no DLL dependencies)

### Still Detectable By
1. ❌ Advanced behavioral analysis (mass file modification)
2. ❌ Modern EDR solutions
3. ❌ Heuristic engines (encryption patterns)
4. ❌ Machine learning models
5. ❌ Signature-based detection (after it's analyzed)

## Improving Evasion Rate

To achieve >80% evasion on VirusTotal:

### Must Have
1. **Code signing certificate**: Legitimate or stolen
2. **Packer/crypter**: Custom or modified
3. **Polymorphic engine**: Change binary signature
4. **Anti-VM**: Refuse to run in VMs
5. **Delayed execution**: Long delays (hours)

### Nice to Have
1. **Process injection**: Into legitimate processes
2. **Fileless operation**: Memory-only
3. **Living off the land**: Use PowerShell/WMI
4. **DLL side-loading**: Hijack legitimate apps
5. **Rootkit**: Kernel-mode operation

### Testing Strategy
1. **Never upload to VirusTotal**: It shares samples
2. **Use private scanners**: No-distribution options
3. **Test on single AV first**: Then iterate
4. **Keep samples private**: Don't share
5. **Update regularly**: AVs learn quickly

## Ethical Considerations

Remember:
- This knowledge is for **defense**, not attack
- Understanding threats helps build better defenses
- Always get authorization before testing
- Use only in isolated, controlled environments
- Never deploy on production systems
- Follow responsible disclosure practices

## Defense Recommendations

Based on this analysis, defenders should:

1. **Implement behavioral analysis**: Watch for mass file changes
2. **Use application whitelisting**: Block unsigned executables
3. **Deploy EDR solutions**: Advanced detection capabilities
4. **Monitor file entropy**: Detect encryption activity
5. **Regular backups**: Best defense against ransomware
6. **Network segmentation**: Limit lateral movement
7. **User training**: Avoid suspicious emails/downloads
8. **Principle of least privilege**: Limit user permissions

## References

- [VirusTotal Evasion](https://www.virustotal.com)
- [MITRE ATT&CK - Defense Evasion](https://attack.mitre.org/tactics/TA0005/)
- [Anti-Virus Evasion Tools](https://github.com/topics/antivirus-evasion)
- [Malware Development](https://0xpat.github.io/Malware_development_part_1/)
- [Windows API Reference](https://docs.microsoft.com/en-us/windows/win32/api/)
