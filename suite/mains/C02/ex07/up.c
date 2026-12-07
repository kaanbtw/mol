#include <stdio.h>
char *ft_strupcase(char *s);
int main(void){char s[]="abC 1z"; char *r=ft_strupcase(s); printf("%s %d\n", s, r==s); char e[]=""; printf("[%s]\n", ft_strupcase(e)); return 0;}
