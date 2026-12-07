#include <stdio.h>
char *ft_strncpy(char *d, char *s, unsigned int n);
int main(void){
    char d[8]; unsigned int i;
    ft_strncpy(d, "ab", 5);
    i = 0; while (i < 5) { printf("%d,", (int)d[i]); i++; }
    printf("\n");
    ft_strncpy(d, "abcdef", 3);
    printf("%c%c%c\n", d[0], d[1], d[2]);
    return 0;
}
