#include <stdio.h>
char *ft_strcpy(char *d, char *s);
int main(void){
    char d[16]; char *r;
    r = ft_strcpy(d, "hi");
    printf("%s %d\n", d, r == d);
    ft_strcpy(d, "");
    printf("[%s]\n", d);
    return 0;
}
