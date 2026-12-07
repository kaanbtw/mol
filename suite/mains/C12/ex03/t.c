#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
t_list *ft_list_last(t_list *begin);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk("a", mk("z", 0));
    printf("%s\n%d\n", (char *)ft_list_last(h)->data, ft_list_last(0) == 0);
    free(h->next); free(h);
    return 0;
}
