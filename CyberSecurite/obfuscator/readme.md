# Polymorphic Reverse SSH Shell

This Python script demonstrates the concept of polymorphic encryption by creating a simple SSH reverse shell that self-modifies its source code after each execution.

**Warning:** This tool is for educational purposes only. Do not use it for any unauthorized activities.

## Prerequisites

* Python 3 installed on the target machine.
* An SSH server running on the attacker machine.

## Setup

1.  Save the Python code as a `.py` file (e.g., `obfuscator.py`).
2.  Make the script executable (if necessary): `chmod +x obfuscator.py`

## Usage

1.  On the attacker machine, start listening for incoming SSH connections on a chosen port (e.g., 5555). You can do this by running an SSH server.

2.  On the target machine, execute the script:
    ```bash
    python3 obfuscator.py
    ```

3.  The script will prompt you to enter the attacker's IP address and the listening port you set up.

4.  After attempting the reverse SSH connection, the script will modify its own source code by adding a random comment at the beginning.

5.  On the attacker machine, you can then connect back to the target machine using SSH on the specified port:
    ```bash
    ssh -p 5555 localhost
    ```
    You will be connecting to the SSH server running on the *target* machine, tunneled through the reverse connection.

## Polymorphism Demonstration

Each time you run the `obfuscator.py` script, it will establish the reverse SSH (if successful) and then add a new random comment to the beginning of the file. This changes the script's content and thus its signature (e.g., its MD5 or SHA hash) without altering its core functionality.

You can observe this by running the script multiple times and then comparing the contents or the hashes of the `obfuscator.py` file after each execution.

## Disclaimer

This script is provided for educational purposes only to illustrate the principles of polymorphic code. The author is not responsible for any misuse of this information. Ensure you have explicit permission before running this script on any system.