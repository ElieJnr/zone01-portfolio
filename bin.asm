section .data
    msg db "Hello World!", 0xa
    lenmsg equ $ -msg

section .text
    global _start
    
_start:
    mov rdx, lenmsg
    mov rsi, msg
    mov rdi, 1 ;syscall
    mov rax, 1
    syscall
    mov rax, 60
    xor rdi, rdi
    syscall