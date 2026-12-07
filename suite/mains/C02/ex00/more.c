#include <stdio.h>
char *ft_strcpy(char *d, char *s);

int main(void)
{
    char d0[64]; char *r0=ft_strcpy(d0, ""); printf("%s %d\n", d0, r0==d0);
    char d1[64]; char *r1=ft_strcpy(d1, "a"); printf("%s %d\n", d1, r1==d1);
    char d2[64]; char *r2=ft_strcpy(d2, "hello"); printf("%s %d\n", d2, r2==d2);
    char d3[64]; char *r3=ft_strcpy(d3, " "); printf("%s %d\n", d3, r3==d3);
    char d4[64]; char *r4=ft_strcpy(d4, "abc def"); printf("%s %d\n", d4, r4==d4);
    char d5[64]; char *r5=ft_strcpy(d5, "ZZZZZZZZZZZZZZZZZZZZ"); printf("%s %d\n", d5, r5==d5);
    return 0;
}
