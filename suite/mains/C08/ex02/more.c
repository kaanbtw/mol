#include "ft_abs.h"
#include <stdio.h>
int main(void){
    { int n=-42; printf("%d\n", ABS(n)); }
    { int n=-1; printf("%d\n", ABS(n)); }
    { int n=0; printf("%d\n", ABS(n)); }
    { int n=1; printf("%d\n", ABS(n)); }
    { int n=5; printf("%d\n", ABS(n)); }
    { int n=100; printf("%d\n", ABS(n)); }
    { int n=-2147483647; printf("%d\n", ABS(n)); }
    { int n=2147483647; printf("%d\n", ABS(n)); }
return 0;}
