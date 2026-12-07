#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
int ft_list_size(t_list *begin);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk("a", mk("b", 0));
    printf("%d\n%d\n", ft_list_size(h), ft_list_size(0));
    free(h->next); free(h);
    return 0;
}
