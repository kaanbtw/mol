#include <stdio.h>
#include <stdlib.h>
char *ft_strdup(char *s);

int main(void)
{
    char *p0=ft_strdup(""); printf("[%s]\n", p0); free(p0);
    char *p1=ft_strdup("a"); printf("[%s]\n", p1); free(p1);
    char *p2=ft_strdup("hello"); printf("[%s]\n", p2); free(p2);
    char *p3=ft_strdup(" "); printf("[%s]\n", p3); free(p3);
    char *p4=ft_strdup("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"); printf("[%s]\n", p4); free(p4);
    char *p5=ft_strdup("0"); printf("[%s]\n", p5); free(p5);
    return 0;
}
