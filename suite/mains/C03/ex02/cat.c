#include <stdio.h>
char *ft_strcat(char *d, char *s);
int main(void){char d[16]="ab"; char *r=ft_strcat(d,"cd"); printf("%s %d\n", d, r==d); ft_strcat(d,""); printf("%s\n", d); return 0;}
