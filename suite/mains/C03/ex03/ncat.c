#include <stdio.h>
char *ft_strncat(char *d, char *s, unsigned int n);
int main(void){char d[16]="ab"; ft_strncat(d,"cdef",2); printf("%s\n", d); ft_strncat(d,"Z",0); printf("%s\n", d); return 0;}
