#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
int main(void){
    t_list *n = ft_create_elem("hi");
    printf("%s %d\n", (char *)n->data, n->next == 0);
    free(n);
    return 0;
}
